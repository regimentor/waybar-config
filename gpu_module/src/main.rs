use serde::Serialize;
use serde_json;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[derive(Serialize)]
struct Response {
    text: String,
}

fn get_history_file() -> PathBuf {
    let mut path =
        PathBuf::from(env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string()));
    path.push("waybar_gpu_history.json");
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

fn get_nvidia_gpu_usage() -> Option<f32> {
    let output = Command::new("nvidia-smi")
        .args(&[
            "--query-gpu=utilization.gpu",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let usage_str = String::from_utf8(output.stdout).ok()?;
    let usage_str = usage_str.trim();
    usage_str.parse::<f32>().ok()
}

fn get_amd_gpu_usage() -> Option<f32> {
    let output = Command::new("rocm-smi")
        .args(&["--showuse", "--csv"])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    // Парсинг вывода rocm-smi (формат может отличаться)
    let output_str = String::from_utf8(output.stdout).ok()?;
    // Простая попытка найти процент использования
    for line in output_str.lines() {
        if line.contains("GPU use") || line.contains("GPU Use") {
            if let Some(usage) = line.split(',').nth(1) {
                if let Ok(val) = usage.trim().parse::<f32>() {
                    return Some(val);
                }
            }
        }
    }
    None
}

fn get_intel_gpu_usage() -> Option<f32> {
    // Для Intel GPU можно использовать intel_gpu_top или другие утилиты
    // Здесь простой вариант через /sys
    let output = Command::new("sh")
        .arg("-c")
        .arg("cat /sys/class/drm/card*/device/gpu_busy_percent 2>/dev/null | head -1")
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let usage_str = String::from_utf8(output.stdout).ok()?;
    let usage_str = usage_str.trim();
    usage_str.parse::<f32>().ok()
}

fn main() {
    let usage = get_nvidia_gpu_usage()
        .or_else(|| get_amd_gpu_usage())
        .or_else(|| get_intel_gpu_usage())
        .unwrap_or(0.0);

    // Работа с графиком
    let mut history = load_history();
    let graph = create_graph(&history, usage);
    history.push(usage);

    // Ограничиваем размер истории
    if history.len() > 4 {
        history.drain(0..history.len() - 4);
    }
    save_history(&history);

    let response = Response {
        text: format!("gpu {} {:.1}", graph, usage),
    };

    println!("{}", serde_json::to_string(&response).unwrap());
}
