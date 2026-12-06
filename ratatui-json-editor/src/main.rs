// main は単に起動ループとイベント処理を格納する場所

mod app; // これがないとコンパイル対象にならない
mod ui;

use ratatui::Terminal;
use ratatui::backend::{Backend, CrosstermBackend};
use ratatui::crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use std::error::Error;
use std::io;

use crate::app::{App, CurrentScreen, CurrentlyEditing};
use crate::ui::ui;

// main 処理
fn main() -> Result<(), Box<dyn Error>> {
    // ターミナルセットアップ
    enable_raw_mode()?;
    let mut stderr = io::stderr(); // This is a special case. Normally using stdout is fine
    execute!(stderr, EnterAlternateScreen, EnableMouseCapture)?;

    let backend = CrosstermBackend::new(stderr);
    let mut terminal = Terminal::new(backend)?;

    // app 作成・起動
    let mut app = App::new();
    let res = run_app(&mut terminal, &mut app);

    // ターミナルを元の状態に戻す（セットアップの逆順で後片付け）
    // run_app の結果は ? で即 return せず res に保持しているので、
    // アプリがエラーで終わってもここの復元処理は必ず実行される

    // raw モードを解除する
    // raw モード中はキー入力がそのまま届き、エコー表示や Enter での行確定、
    // Ctrl+C でのプロセス終了などが無効になっている。
    // 解除し忘れると、終了後のシェルで入力文字が表示されないなど端末が壊れた状態になる
    disable_raw_mode()?;

    // execute! マクロで複数のコマンドをまとめて端末に送る
    execute!(
        // Terminal が所有している出力先（stderr）への可変参照を取り出す
        terminal.backend_mut(),
        // 代替画面を抜けて、アプリ起動前のシェル画面に戻す（vim や less の終了時と同じ）
        LeaveAlternateScreen,
        // マウスイベントの受け取りをやめる
        DisableMouseCapture
    )?;

    // ratatui は描画中にカーソルを隠すので、再表示しておく
    terminal.show_cursor()?;

    if let Ok(do_print) = res {
        if do_print {
            app.print_json()?;
        }
    } else if let Err(err) = res {
        println!("{err:?}");
    }

    Ok(())
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>, app: &mut App) -> io::Result<bool>
where
    io::Error: From<B::Error>,
{
    // UI ループ
    loop {
        // 画面描画
        terminal.draw(|f| ui(f, app))?;

        // どの画面にいるか判定・キー入力を受け取り、処理を振り分ける
        if let Event::Key(key) = event::read()? {
            if key.kind == event::KeyEventKind::Release {
                // Skip events that are not KeyEventKind::Press
                continue;
            }
            match app.current_screen {
                CurrentScreen::Main => match key.code {
                    // 編集画面へ移動し、Key の入力から始める
                    KeyCode::Char('e') => {
                        app.current_screen = CurrentScreen::Editing;
                        app.currently_editing = Some(CurrentlyEditing::Key);
                    }
                    KeyCode::Char('q') => {
                        app.current_screen = CurrentScreen::Exiting;
                    }
                    _ => {}
                },
                CurrentScreen::Exiting => match key.code {
                    KeyCode::Char('y') => {
                        return Ok(true);
                    }
                    KeyCode::Char('n') | KeyCode::Char('q') => {
                        return Ok(false);
                    }
                    _ => {}
                },
                CurrentScreen::Editing if key.kind == KeyEventKind::Press => match key.code {
                    KeyCode::Enter => {
                        if let Some(editing) = &app.currently_editing {
                            match editing {
                                // Key 入力中なら Value の入力へ進む
                                CurrentlyEditing::Key => {
                                    app.currently_editing = Some(CurrentlyEditing::Value);
                                }
                                // Value 入力中なら save_key_value() でペアを保存して Main に戻る
                                CurrentlyEditing::Value => {
                                    app.save_key_value();
                                    app.current_screen = CurrentScreen::Main;
                                }
                            }
                        }
                    }
                    KeyCode::Backspace => {
                        if let Some(editing) = &app.currently_editing {
                            match editing {
                                // 入力中の欄の最後の1文字を消す
                                CurrentlyEditing::Key => {
                                    app.key_input.pop();
                                }
                                CurrentlyEditing::Value => {
                                    app.value_input.pop();
                                }
                            }
                        }
                    }
                    KeyCode::Esc => {
                        app.current_screen = CurrentScreen::Main;
                        app.currently_editing = None;
                    }
                    // k, vを入れ替える
                    KeyCode::Tab => {
                        app.toggle_editing();
                    }
                    // 入力中の末尾に追加する
                    KeyCode::Char(value) => {
                        if let Some(editing) = &app.currently_editing {
                            match editing {
                                CurrentlyEditing::Key => {
                                    app.key_input.push(value);
                                }
                                CurrentlyEditing::Value => {
                                    app.value_input.push(value);
                                }
                            }
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }
}
