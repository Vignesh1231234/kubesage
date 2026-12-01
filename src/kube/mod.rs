//! kube-rs cluster integration (Stage 2). Offline-first; falls back gracefully.

use k8s_openapi::api::core::v1::{ContainerStatus, Event, Pod};
use kube::api::ListParams;
use kube::{Api, Client, ResourceExt};

use crate::diagnosis::{diagnose, Diagnosis};
use crate::error::KubesageError;
use crate::rules::Rule;

fn push(s: &mut String, label: &str, v: &str) {
    if !v.is_empty() {
        s.push_str(label);
        s.push_str(v);
        s.push('\n');
    }
}

fn container_status_text(cs: &ContainerStatus, out: &mut String) {
    if let Some(state) = &cs.state {
        if let Some(w) = &state.waiting {
            push(out, "reason: ", w.reason.as_deref().unwrap_or(""));
            push(out, "message: ", w.message.as_deref().unwrap_or(""));
        }
        if let Some(t) = &state.terminated {
            push(out, "reason: ", t.reason.as_deref().unwrap_or(""));
            push(out, "message: ", t.message.as_deref().unwrap_or(""));
            out.push_str(&format!("exit code {}\n", t.exit_code));
            push(
                out,
                "signal: ",
                t.signal.map(|x| x.to_string()).as_deref().unwrap_or(""),
            );
        }
    }
    if let Some(last) = &cs.last_state {
        if let Some(t) = &last.terminated {
            push(out, "previous reason: ", t.reason.as_deref().unwrap_or(""));
            out.push_str(&format!("previous exit code {}\n", t.exit_code));
        }
    }
}

fn pod_text(pod: &Pod) -> String {
    let mut s = String::new();
    let name = pod.name_any();
    push(&mut s, "pod ", &name);
    if let Some(status) = &pod.status {
        push(&mut s, "phase: ", status.phase.as_deref().unwrap_or(""));
        if let Some(conds) = &status.conditions {
            for c in conds {
                s.push_str(&format!(
                    "condition {}={} {}\n",
                    c.type_,
                    c.status,
                    c.message.clone().unwrap_or_default()
                ));
            }
        }
        if let Some(css) = &status.container_statuses {
            for cs in css {
                s.push_str(&format!(
                    "container {} restartCount={}\n",
                    cs.name, cs.restart_count
                ));
                container_status_text(cs, &mut s);
            }
        }
        if let Some(ics) = &status.init_container_statuses {
            for cs in ics {
                s.push_str(&format!(
                    "init container {} restartCount={}\n",
                    cs.name, cs.restart_count
                ));
                container_status_text(cs, &mut s);
            }
        }
    }
    s
}

/// Diagnose a live pod (+ its events) via kube-rs. Falls back to `fallback_text` if no cluster.
pub async fn diagnose_pod(
    name: &str,
    namespace: &str,
    known: &[Rule],
    fallback_text: &str,
) -> Result<Vec<Diagnosis>, KubesageError> {
    match Client::try_default().await {
        Ok(client) => {
            let pods: Api<Pod> = Api::namespaced(client.clone(), namespace);
            let pod = pods
                .get(name)
                .await
                .map_err(|e| KubesageError::KubeConnection(e.to_string()))?;
            let mut text = pod_text(&pod);
            // pod events
            let events: Api<Event> = Api::namespaced(client, namespace);
            if let Ok(list) = events
                .list(&ListParams::default().fields(&format!("involvedObject.name={name}")))
                .await
            {
                for e in list.items {
                    if let (Some(reason), Some(msg)) = (e.reason, e.message) {
                        text.push_str(&format!("event {reason}: {msg}\n"));
                    }
                }
            }
            Ok(diagnose(&text, known))
        }
        Err(e) => {
            if !fallback_text.trim().is_empty() {
                Ok(diagnose(fallback_text, known))
            } else {
                Err(KubesageError::KubeConnection(e.to_string()))
            }
        }
    }
}

/// Cluster-wide scan: list pods, collect non-healthy ones, diagnose. Falls back to `fallback_text`.
pub async fn scan_cluster(
    namespace: Option<&str>,
    known: &[Rule],
    fallback_text: &str,
) -> Result<Vec<Diagnosis>, KubesageError> {
    match Client::try_default().await {
        Ok(client) => {
            let pods_api: Api<Pod> = match namespace {
                Some(ns) => Api::namespaced(client, ns),
                None => Api::all(client),
            };
            let list = pods_api
                .list(&ListParams::default())
                .await
                .map_err(|e| KubesageError::KubeConnection(e.to_string()))?;
            let mut aggregate = String::new();
            for pod in list.items {
                let phase = pod
                    .status
                    .as_ref()
                    .and_then(|s| s.phase.clone())
                    .unwrap_or_default();
                let name = pod.name_any();
                if phase != "Running" && phase != "Succeeded" {
                    aggregate.push_str(&pod_text(&pod));
                    aggregate.push('\n');
                }
                // also catch Running-but-CrashLooping containers
                if let Some(css) = pod
                    .status
                    .as_ref()
                    .and_then(|s| s.container_statuses.as_ref())
                {
                    for cs in css {
                        if cs.restart_count > 0 || !cs.ready {
                            aggregate.push_str(&format!(
                                "pod {name} container {} restartCount={}\n",
                                cs.name, cs.restart_count
                            ));
                            container_status_text(cs, &mut aggregate);
                        }
                    }
                }
            }
            Ok(diagnose(&aggregate, known))
        }
        Err(e) => {
            if !fallback_text.trim().is_empty() {
                Ok(diagnose(fallback_text, known))
            } else {
                Err(KubesageError::KubeConnection(e.to_string()))
            }
        }
    }
}
