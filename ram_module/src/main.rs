use serde::Serialize;
use serde_json;
use std::env;
use std::fs;
use std::path::PathBuf;
use sysinfo::System;

#[derive(Serialize)]
struct Response {
    text: String,
}

fn get_history_file() -> PathBuf {
    let mut path =
        PathBuf::from(env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string()));
    path.push("waybar_ram_history.json");
    path
}

fn load_history() -> Vec<f32> {
    let history_file = get_history_file();
    if let Ok(content) = fs::read_to_string(&history_file) {
        if let Ok(history) = serde_json::from_str::<Vec<f32>>(&content) {
            return history;
        }
    }
    Vec::new()
}

fn save_history(history: &[f32]) {
    let history_file = get_history_file();
    if let Ok(json) = serde_json::to_string(history) {
        let _ = fs::write(&history_file, json);
    }
}

fn create_graph(history: &[f32], current: f32) -> String {
    const GRAPH_CHARS: &[char] = &['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    const GRAPH_WIDTH: usize = 4;

    let mut graph_history = history.to_vec();
    graph_history.push(current);

    // Ограничиваем размер истории
    if graph_history.len() > GRAPH_WIDTH {
        graph_history.drain(0..graph_history.len() - GRAPH_WIDTH);
    }

    if graph_history.is_empty() {
        return String::new();
    }

    // Используем фиксированный максимум 100% для корректного масштабирования
    const MAX_USAGE: f32 = 100.0;

    graph_history
        .iter()
        .map(|&val| {
            let normalized = (val / MAX_USAGE).min(1.0).max(0.0);
            let index = (normalized * (GRAPH_CHARS.len() - 1) as f32) as usize;
            GRAPH_CHARS[index.min(GRAPH_CHARS.len() - 1)]
        })
        .collect()
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit_index = 0;

    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    if unit_index == 0 {
        format!("{} {}", size as u64, UNITS[unit_index])
    } else {
        format!("{:.1} {}", size, UNITS[unit_index])
    }
}

fn main() {
    let mut sys = System::new_all();
    sys.refresh_memory();

    let total_memory = sys.total_memory();
    let used_memory = sys.used_memory();
    let memory_percent = if total_memory > 0 {
        (used_memory as f64 / total_memory as f64) * 100.0
    } else {
        0.0
    } as f32;

    // Работа с графиком
    let mut history = load_history();
    let graph = create_graph(&history, memory_percent);
    history.push(memory_percent);

    // Ограничиваем размер истории
    if history.len() > 4 {
        history.drain(0..history.len() - 4);
    }
    save_history(&history);

    let used_str = format_bytes(used_memory);
    let total_str = format_bytes(total_memory);

    let response = Response {
        text: format!("ram {}\n{}/{}", graph, used_str, total_str),
    };

    println!("{}", serde_json::to_string(&response).unwrap());
}
