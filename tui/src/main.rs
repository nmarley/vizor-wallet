//! Vizor TUI skeleton spike.
//!
//! This binary renders the full screen set against mock data so we can
//! evaluate the terminal look-and-feel before wiring the real wallet-core.
//! Nothing here touches real keys, crypto, or the network.

mod app;
mod input;
mod mock;
mod onboarding;
mod ui;

use std::io::{self, Stdout};
use std::time::{Duration, Instant};

use crossterm::{
    event::{self, Event},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use app::App;

type Tui = Terminal<CrosstermBackend<Stdout>>;

const TICK: Duration = Duration::from_millis(400);

fn setup_terminal() -> io::Result<Tui> {
    let mut stdout = io::stdout();
    enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen)?;
    Terminal::new(CrosstermBackend::new(stdout))
}

fn restore_terminal(terminal: &mut Tui) -> io::Result<()> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()
}

fn main() -> io::Result<()> {
    // Headless smoke/preview: render every screen to a text backend and print,
    // without touching the real terminal. Used to eyeball layout in CI/agents.
    if std::env::var_os("VIZOR_TUI_DUMP").is_some() {
        dump_screens();
        return Ok(());
    }

    let mut terminal = setup_terminal()?;
    // Default to first-run onboarding for the spike so the flow is reachable.
    // `VIZOR_TUI_EXISTING=1` starts at the unlock screen instead, to demo the
    // returning-user path.
    let mut app = if std::env::var_os("VIZOR_TUI_EXISTING").is_some() {
        App::new()
    } else {
        App::new_first_run()
    };

    let res = run(&mut terminal, &mut app);

    restore_terminal(&mut terminal)?;
    res
}

/// Render each screen state to ratatui's `TestBackend` and print it as text.
fn dump_screens() {
    use app::{ReceiveKind, Screen, SendField, SendStage};
    use onboarding::{BirthdayMode, Stage};
    use ratatui::backend::TestBackend;

    let (w, h) = (96u16, 30u16);

    let mut states: Vec<(String, Box<dyn Fn(&mut App)>)> = Vec::new();

    // --- Onboarding flow ---
    states.push((
        "Onboarding · Welcome".into(),
        Box::new(|a: &mut App| {
            a.screen = Screen::Onboarding;
            a.onboarding.stage = Stage::Welcome;
        }),
    ));
    states.push((
        "Onboarding · Network select".into(),
        Box::new(|a: &mut App| {
            a.screen = Screen::Onboarding;
            a.onboarding.stage = Stage::NetworkSelect;
            a.onboarding.network_selected = 2;
        }),
    ));
    states.push((
        "Onboarding · Create set password".into(),
        Box::new(|a: &mut App| {
            a.screen = Screen::Onboarding;
            a.onboarding.stage = Stage::CreateSetPassword;
            a.onboarding.password = "hunter2!".into();
            a.onboarding.confirm = "hunter".into();
            a.onboarding.password_error = Some("Passwords do not match.".into());
        }),
    ));
    states.push((
        "Onboarding · Create show seed (hidden)".into(),
        Box::new(|a: &mut App| {
            a.screen = Screen::Onboarding;
            a.onboarding.stage = Stage::CreateShowSeed;
            a.onboarding.seed_revealed = false;
        }),
    ));
    states.push((
        "Onboarding · Create show seed (revealed + ack)".into(),
        Box::new(|a: &mut App| {
            a.screen = Screen::Onboarding;
            a.onboarding.stage = Stage::CreateShowSeed;
            a.onboarding.seed_revealed = true;
            a.onboarding.seed_acknowledged = true;
        }),
    ));
    states.push((
        "Onboarding · Create done".into(),
        Box::new(|a: &mut App| {
            a.screen = Screen::Onboarding;
            a.onboarding.stage = Stage::CreateDone;
        }),
    ));
    states.push((
        "Onboarding · Import enter seed".into(),
        Box::new(|a: &mut App| {
            a.screen = Screen::Onboarding;
            a.onboarding.stage = Stage::ImportEnterSeed;
            a.onboarding.import_seed = "abandon abandon abandon abandon abandon abandon".into();
        }),
    ));
    states.push((
        "Onboarding · Import birthday".into(),
        Box::new(|a: &mut App| {
            a.screen = Screen::Onboarding;
            a.onboarding.stage = Stage::ImportBirthday;
            a.onboarding.birthday_mode = BirthdayMode::Custom;
            a.onboarding.birthday_input = "2600000".into();
        }),
    ));

    // --- Main app ---
    states.push(("Unlock".into(), Box::new(|_a: &mut App| {})));
    states.push((
        "Unlock (error)".into(),
        Box::new(|a: &mut App| {
            a.password_input = "abc".into();
            a.unlock_error = true;
        }),
    ));
    states.push((
        "Home".into(),
        Box::new(|a: &mut App| a.screen = Screen::Home),
    ));
    states.push((
        "Receive (unified)".into(),
        Box::new(|a: &mut App| {
            a.screen = Screen::Receive;
            a.receive_kind = ReceiveKind::Unified;
        }),
    ));
    states.push((
        "Send (editing)".into(),
        Box::new(|a: &mut App| {
            a.screen = Screen::Send;
            a.send_field = SendField::Amount;
            a.send_address = "u1recipient...9xk2".into();
            a.send_amount = "1.5".into();
        }),
    ));
    states.push((
        "Send (confirm)".into(),
        Box::new(|a: &mut App| {
            a.screen = Screen::Send;
            a.send_address = "u1recipient...9xk2".into();
            a.send_amount = "1.5".into();
            a.send_stage = SendStage::Confirming;
        }),
    ));
    states.push((
        "Transactions".into(),
        Box::new(|a: &mut App| {
            a.screen = Screen::Transactions;
            a.tx_selected = 1;
        }),
    ));
    states.push((
        "Transaction detail".into(),
        Box::new(|a: &mut App| {
            a.screen = Screen::Transactions;
            a.tx_selected = 0;
            a.tx_detail_open = true;
        }),
    ));
    states.push((
        "Settings".into(),
        Box::new(|a: &mut App| {
            a.screen = Screen::Settings;
            a.settings_selected = 2;
        }),
    ));

    for (name, setup) in states {
        let mut app = App::new();
        setup(&mut app);
        let backend = TestBackend::new(w, h);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| ui::draw(f, &app)).unwrap();
        let text = buffer_to_string(terminal.backend().buffer(), w, h);
        println!("\n===== {name} =====");
        println!("{text}");
    }
}

fn buffer_to_string(buf: &ratatui::buffer::Buffer, w: u16, h: u16) -> String {
    let mut out = String::new();
    for y in 0..h {
        for x in 0..w {
            out.push_str(buf[(x, y)].symbol());
        }
        // trim trailing spaces for readable output
        while out.ends_with(' ') {
            out.pop();
        }
        out.push('\n');
    }
    out
}

fn run(terminal: &mut Tui, app: &mut App) -> io::Result<()> {
    let mut last_tick = Instant::now();

    loop {
        terminal.draw(|f| ui::draw(f, app))?;

        // Poll for input, but wake up at least every tick to animate sync.
        let timeout = TICK
            .checked_sub(last_tick.elapsed())
            .unwrap_or(Duration::ZERO);

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == event::KeyEventKind::Press {
                    input::handle_key(app, key);
                }
            }
        }

        if app.should_quit {
            break;
        }

        if last_tick.elapsed() >= TICK {
            advance_mock_sync(app);
            last_tick = Instant::now();
        }
    }

    Ok(())
}

/// Nudge the mock sync forward so the gauge/header animate during the spike.
/// The mock starts 68 blocks behind the tip; this walks it to 100%.
fn advance_mock_sync(app: &mut App) {
    const BEHIND: u64 = 68;
    let sync = &mut app.wallet.sync;
    if !sync.syncing {
        return;
    }

    let start = sync.chain_tip.saturating_sub(BEHIND);
    if sync.scanned_height < sync.chain_tip {
        sync.scanned_height = (sync.scanned_height + 8).min(sync.chain_tip);
        let done = sync.scanned_height.saturating_sub(start);
        sync.percent = (done as f64 / BEHIND as f64).clamp(0.0, 1.0);
    } else {
        sync.percent = 1.0;
        sync.syncing = false;
        app.status = Some("Sync complete".to_string());
    }
}
