use cpal::{traits::{DeviceTrait, HostTrait, StreamTrait}, FromSample, Sample, SampleFormat, SizedSample};
use std::{error::Error, io::{self, Write}, sync::mpsc::{self, SyncSender}, thread, time::Duration};
use tinyasr::{Event, Models, Session, Word};
use windows_sys::Win32::UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn microphone<T: SizedSample + Sample>(device: &cpal::Device, cfg: &cpal::StreamConfig,
    audio: SyncSender<Vec<f32>>, errors: mpsc::Sender<String>) -> Result<cpal::Stream>
where f32: FromSample<T> {
    let channels = cfg.channels as usize;
    let rate = cfg.sample_rate.0;
    let mut phase = 0u64;
    let mut previous = 0.0;
    let failures = errors.clone();
    Ok(device.build_input_stream(cfg, move |data: &[T], _| {
        let mut mono = Vec::new();
        for frame in data.chunks_exact(channels) {
            let current = frame.iter().map(|v| v.to_sample::<f32>()).sum::<f32>() / channels as f32;
            phase += 16000;
            while phase >= rate as u64 {
                phase -= rate as u64;
                mono.push(current + (previous - current) * phase as f32 / 16000.0);
            }
            previous = current;
        }
        if audio.try_send(mono).is_err() {
            let _ = failures.send("Captura interrompida. O reconhecimento não acompanhou o microfone.".into());
        }
    }, move |e| { let _ = errors.send(e.to_string()); }, None)?)
}

// Match both the foreground window and its focused native control.
fn focus() -> (usize, usize) {
    unsafe {
        let window = GetForegroundWindow();
        let mut info: GUITHREADINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
        GetGUIThreadInfo(0, &mut info);
        (window as usize, info.hwndFocus as usize)
    }
}

fn type_text(text: &str) -> bool {
    let mut events = Vec::new();
    for unit in text.encode_utf16() {
        for flags in [KEYEVENTF_UNICODE, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP] {
            let mut event: INPUT = unsafe { std::mem::zeroed() };
            event.r#type = INPUT_KEYBOARD;
            event.Anonymous.ki.wScan = unit;
            event.Anonymous.ki.dwFlags = flags;
            events.push(event);
        }
    }
    unsafe { SendInput(events.len() as u32, events.as_ptr(), std::mem::size_of::<INPUT>() as i32) == events.len() as u32 }
}

fn words(items: &[Word]) -> String {
    let mut text = String::new();
    for word in items {
        if !text.is_empty() && !word.join { text.push(' '); }
        text.push_str(&word.text);
    }
    text
}

fn record(models: &Models) -> Result<()> {
    let target = focus();
    let device = cpal::default_host().default_input_device().ok_or("Microfone indisponível")?;
    let config = device.default_input_config()?;
    let (tx, rx) = mpsc::sync_channel(256);
    let (et, er) = mpsc::channel();
    let stream = match config.sample_format() {
        SampleFormat::F32 => microphone::<f32>(&device, &config.into(), tx, et)?,
        SampleFormat::I16 => microphone::<i16>(&device, &config.into(), tx, et)?,
        SampleFormat::U16 => microphone::<u16>(&device, &config.into(), tx, et)?,
        SampleFormat::I32 => microphone::<i32>(&device, &config.into(), tx, et)?,
        _ => return Err("Formato de microfone incompatível".into()),
    };
    let mut session = Session::new(models, "pt", Default::default())?;
    let mut inserted = false;
    let active_target = std::cell::Cell::new(true);
    let mut deliver = |events: Vec<Event>| {
        for event in events {
            match event {
                Event::Commit(items) if !items.is_empty() => {
                    let text = words(&items);
                    println!("\n{text}");
                    if active_target.get() && focus() == target {
                        active_target.set(type_text(&format!("{}{text}", if inserted {" "} else {""})));
                        inserted = true;
                    } else { active_target.set(false); }
                    if !active_target.get() { println!("Texto disponível nesta janela. Inserção suspensa."); }
                }
                Event::Partial { mut open, tail } => {
                    open.extend(tail);
                    print!("\r{}   ", words(&open));
                    let _ = io::stdout().flush();
                }
                _ => {}
            }
        }
    };
    stream.play()?;
    println!("Ouvindo… Ctrl+Alt+D para concluir.");
    loop {
        if focus() != target { active_target.set(false); }
        if let Ok(e) = er.try_recv() { return Err(e.into()); }
        if hotkey() { break; }
        if let Ok(chunk) = rx.recv_timeout(Duration::from_millis(20)) { deliver(session.push(&chunk)); }
    }
    drop(stream);
    while let Ok(chunk) = rx.try_recv() { deliver(session.push(&chunk)); }
    deliver(session.finish());
    Ok(())
}

fn hotkey() -> bool {
    unsafe {
        let mut msg = std::mem::zeroed();
        PeekMessageW(&mut msg, std::ptr::null_mut(), WM_HOTKEY, WM_HOTKEY, PM_REMOVE) != 0
    }
}

fn run() -> Result<()> {
    if std::env::args().any(|a| a == "--codex") {
        println!("Pasta do projeto Git para o Codex:");
        let mut folder = String::new();
        io::stdin().read_line(&mut folder)?;
        let project = std::fs::canonicalize(folder.trim().trim_matches('"'))?;
        println!("Com o ditado aberto, pressione Ctrl+Alt+D, dite a tarefa, conclua com o mesmo atalho e pressione Enter.");
        let mut task = String::new();
        io::stdin().read_line(&mut task)?;
        if task.trim().is_empty() { return Ok(()); }
        println!("Projeto: {}\nPedido: {}\nEnviar ao Codex em modo de leitura? [s/N]", project.display(), task.trim());
        let mut confirm = String::new();
        io::stdin().read_line(&mut confirm)?;
        if confirm.trim().eq_ignore_ascii_case("s") {
            use std::process::{Command, Stdio};
            let mut child = Command::new("codex.exe").args(["exec","--sandbox","read-only","-"])
                .current_dir(project).stdin(Stdio::piped()).spawn()
                .map_err(|e| format!("Não foi possível iniciar codex.exe. Confira se o CLI está no PATH. {e}"))?;
            let write = child.stdin.take().unwrap().write_all(task.as_bytes());
            let status = child.wait()?;
            write?;
            if !status.success() { return Err(format!("Codex terminou com {status}").into()); }
        }
        return Ok(());
    }
    let dir = std::env::current_exe()?.parent().unwrap().to_owned();
    println!("Carregando o modelo português…");
    let mut models = Models::load_file(dir.join("modelo.tzf"), dir.join("silero.onnx"))?;
    models.set_threads(thread::available_parallelism()?.get().min(4));
    if std::env::args().any(|a| a == "--self-test") {
        let mut session = Session::new(&models, "pt", Default::default())?;
        let audio = if let Some(path) = std::env::args().nth(2) {
            std::fs::read(path)?.chunks_exact(2)
                .map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect()
        } else { vec![0.0; 16000] };
        for chunk in audio.chunks(320) {
            for event in session.push(chunk) {
                if let Event::Commit(items) = event { println!("{}", words(&items)); }
            }
        }
        for event in session.finish() {
            if let Event::Commit(items) = event { println!("{}", words(&items)); }
        }
        println!("Modelo e sessão PT verificados.");
        return Ok(());
    }
    if unsafe { RegisterHotKey(std::ptr::null_mut(), 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'D' as u32) } == 0 {
        return Err("Ctrl+Alt+D já está em uso. Feche a outra instância ou libere o atalho.".into());
    }
    loop {
        println!("Pronto. Posicione o cursor e pressione Ctrl+Alt+D.");
        while !hotkey() { thread::sleep(Duration::from_millis(25)); }
        if let Err(e) = record(&models) { eprintln!("Ditado interrompido: {e}"); }
    }
}
fn main() {
    if let Err(e) = run() { eprintln!("{e}"); std::process::exit(1); }
}
