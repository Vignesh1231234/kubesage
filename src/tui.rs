//! ratatui interactive TUI (Stage 4).

use std::io::{self, Stdout};

use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
    Terminal,
};

use crate::diagnosis::Diagnosis;

struct App {
    diags: Vec<Diagnosis>,
    state: ListState,
}

impl App {
    fn new(diags: Vec<Diagnosis>) -> Self {
        let mut state = ListState::default();
        if !diags.is_empty() {
            state.select(Some(0));
        }
        Self { diags, state }
    }
    fn next(&mut self) {
        let i = match self.state.selected() {
            Some(i) if i + 1 < self.diags.len() => i + 1,
            _ => 0,
        };
        self.state.select(Some(i));
    }
    fn prev(&mut self) {
        let i = match self.state.selected() {
            Some(0) | None => self.diags.len().saturating_sub(1),
            Some(i) => i - 1,
        };
        self.state.select(Some(i));
    }
}

/// Run the TUI over a list of diagnoses. `q`/Esc quit; ↑/↓ navigate.
pub fn run(diags: Vec<Diagnosis>) -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(diags);
    let result = event_loop(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    result
}

fn event_loop(terminal: &mut Terminal<CrosstermBackend<Stdout>>, app: &mut App) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui(f, app))?;
        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                KeyCode::Down | KeyCode::Char('j') => app.next(),
                KeyCode::Up | KeyCode::Char('k') => app.prev(),
                _ => {}
            }
        }
    }
}

fn ui(f: &mut ratatui::Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(35), Constraint::Percentage(65)])
        .split(f.area());

    let items: Vec<ListItem> = app
        .diags
        .iter()
        .map(|d| {
            ListItem::new(format!(
                "[{:>3.0}%] {}  ({})",
                d.confidence * 100.0,
                d.title,
                d.category
            ))
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" KubeSage — diagnoses (↑/↓, q to quit) "),
        )
        .highlight_style(
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▶ ");
    f.render_stateful_widget(list, chunks[0], &mut app.state.clone());

    let detail = if let Some(i) = app.state.selected() {
        let d = &app.diags[i];
        let mut s = String::new();
        s.push_str(&format!(
            "# {} [confidence {:.0}%]\n\n",
            d.title,
            d.confidence * 100.0
        ));
        s.push_str(&format!("root cause:\n{}\n\n", d.root_cause));
        s.push_str("fix:\n");
        for x in &d.fix {
            s.push_str(&format!("  - {x}\n"));
        }
        s.push_str("\ncopy-paste kubectl:\n");
        for k in &d.kubectl_fix {
            s.push_str(&format!("  {k}\n"));
        }
        s
    } else if app.diags.is_empty() {
        "No known pattern matched.".to_string()
    } else {
        String::new()
    };

    let para = Paragraph::new(detail)
        .block(Block::default().borders(Borders::ALL).title(" details "))
        .wrap(Wrap { trim: true });
    f.render_widget(para, chunks[1]);
}
