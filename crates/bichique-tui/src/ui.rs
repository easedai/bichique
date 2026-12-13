use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};

use crate::app::App;

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let outer = Layout::vertical([Constraint::Min(3), Constraint::Length(1)]).split(area);
    let columns = Layout::horizontal([
        Constraint::Percentage(25),
        Constraint::Percentage(50),
        Constraint::Percentage(25),
    ])
    .split(outer[0]);

    draw_sessions(frame, app, columns[0]);
    draw_transcript(frame, app, columns[1]);
    draw_side_pane(frame, app, columns[2]);

    let footer = Paragraph::new(Line::from(vec![
        Span::styled(
            "q",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" quit  "),
        Span::styled(
            "j/k",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" navigate  "),
        Span::styled(
            "a",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" approve  "),
        Span::styled(
            "d",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        ),
        Span::raw(" deny  |  "),
        Span::styled(app.status.clone(), Style::default().fg(Color::Cyan)),
    ]))
    .style(Style::default().bg(Color::Black));
    frame.render_widget(footer, outer[1]);
}

fn draw_sessions(frame: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let items: Vec<ListItem> = app
        .sessions
        .iter()
        .map(|session| {
            let short_id: String = session.id.to_string().chars().take(8).collect();
            ListItem::new(Line::from(vec![
                Span::styled(short_id, Style::default().fg(Color::DarkGray)),
                Span::raw(" "),
                Span::styled(
                    session.title.clone(),
                    Style::default().add_modifier(Modifier::BOLD),
                ),
                Span::raw("  "),
                Span::styled(session.status.clone(), Style::default().fg(Color::DarkGray)),
            ]))
        })
        .collect();
    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Sessions"))
        .highlight_style(Style::default().bg(Color::DarkGray).fg(Color::White))
        .highlight_symbol("> ");
    let mut state = ListState::default();
    state.select(Some(app.selected));
    frame.render_stateful_widget(list, area, &mut state);
}

fn draw_transcript(frame: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let lines: Vec<Line> = app
        .transcript
        .iter()
        .flat_map(|line| {
            let color = match line.role.as_str() {
                "you" => Color::Cyan,
                "assistant" => Color::Green,
                "error" => Color::Red,
                "tool call" | "tool result" => Color::Magenta,
                _ => Color::Yellow,
            };
            let prefix = Span::styled(
                format!("{}: ", line.role),
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            );
            let content = Span::raw(line.content.clone());
            vec![Line::from(vec![prefix, content])]
        })
        .collect();

    let inner_height = usize::from(area.height.saturating_sub(2));
    let scroll = lines.len().saturating_sub(inner_height);
    let scroll = u16::try_from(scroll).unwrap_or(u16::MAX);
    let paragraph = Paragraph::new(lines)
        .block(Block::default().borders(Borders::ALL).title("Transcript"))
        .wrap(Wrap { trim: true })
        .scroll((scroll, 0));
    frame.render_widget(paragraph, area);
}

fn draw_side_pane(frame: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let title = if app.pending.is_some() {
        "Diff / Approval"
    } else {
        "Diff"
    };
    let mut lines: Vec<Line> = Vec::new();
    if let Some(pending) = &app.pending {
        lines.push(Line::from(Span::styled(
            "Approval required",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(format!("tool: {}", pending.tool)));
        lines.push(Line::from(format!("args: {}", pending.arguments)));
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "a approve    d deny",
            Style::default().fg(Color::Cyan),
        )));
    } else if let Some(diff) = &app.diff {
        lines.extend(diff.lines().map(|line| Line::from(line.to_string())));
    } else {
        lines.push(Line::from(Span::styled(
            "No diff produced yet.",
            Style::default().fg(Color::DarkGray),
        )));
    }

    let paragraph = Paragraph::new(lines)
        .block(Block::default().borders(Borders::ALL).title(title))
        .wrap(Wrap { trim: true });
    frame.render_widget(paragraph, area);
}
