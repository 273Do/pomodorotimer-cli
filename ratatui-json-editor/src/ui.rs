// ui の実装

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, List, ListItem, Paragraph},
};

use crate::app::App;

pub fn ui(frame: &mut Frame, app: &App) {
    // セクションを作成 3画面に分ける
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // 3行固定
            Constraint::Min(1),    // 残りの行を全て使う
            Constraint::Length(3),
        ])
        .split(frame.area()); // 今のターミナル画面全体の大きさ

    // 境界線付きエリア
    let title_block = Block::default() // 枠線を作成
        .borders(Borders::ALL) // 全てに枠線
        .style(Style::default()); // 色は初期設定

    let title = Paragraph::new(Text::styled(
        // 表示する文字を作成
        "Create New Json",
        Style::default().fg(Color::Green),
    ))
    .block(title_block); // 作った枠で囲む

    frame.render_widget(title, chunks[0]); // 一段目に描画する

    // ペアのリスト
    let mut list_items = Vec::<ListItem>::new();

    for key in app.pairs.keys() {
        list_items.push(ListItem::new(Line::from(Span::styled(
            format!("{: <25} : {}", key, app.pairs.get(key).unwrap()),
            Style::default().fg(Color::Yellow),
        ))));
    }

    let list = List::new(list_items);

    frame.render_widget(list, chunks[1]);
}
