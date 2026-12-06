// main は単に起動ループとイベント処理を格納する場所

mod app; // これがないとコンパイル対象にならない

use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{EnterAlternateScreen, disable_raw_mode, enable_raw_mode};
use ratatui::crossterm::terminal::{LeaveAlternateScreen, enable_raw_mode};
use std::io;

use crate::app::App;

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
