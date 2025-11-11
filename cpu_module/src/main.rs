use serde::Serialize;
use serde_json;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::thread;
use std::time::Duration;
use sysinfo::System;

#[derive(Serialize)]
struct Response {
    text: String,
}

fn get_history_file() -> PathBuf {
    let mut path =
        PathBuf::from(env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string()));
    path.push("waybar_cpu_history.json");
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

fn get_cpu_temperature() -> Option<f32> {
    // Получение температуры через сенсор k10temp
    if let Ok(output) = Command::new("sh")
        .arg("-c")
        .arg("sensors k10temp -A | grep -E 'Tdie|Tctl' | grep -oE '[0-9]+\\.[0-9]+' | head -1")
        .output()
    {
        if output.status.success() {
            if let Ok(temp_str) = String::from_utf8(output.stdout) {
                if let Ok(temp) = temp_str.trim().parse::<f32>() {
                    return Some(temp);
                }
            }
        }
    }

    // Альтернативный вариант - поиск k10temp в общем выводе sensors
    if let Ok(output) = Command::new("sh")
        .arg("-c")
        .arg("sensors | grep -A 5 'k10temp' | grep -E 'Tdie|Tctl|temp1' | grep -oE '[0-9]+\\.[0-9]+' | head -1")
        .output()
    {
        if output.status.success() {
            if let Ok(temp_str) = String::from_utf8(output.stdout) {
                if let Ok(temp) = temp_str.trim().parse::<f32>() {
                    return Some(temp);
                }
            }
        }
    }

    None
}

fn get_cpu_fan_speed() -> Option<u32> {
    // Получение скорости вентилятора CPU из asus-isa-000a
    if let Ok(output) = Command::new("sh")
        .arg("-c")
        .arg("sensors asus-isa-000a -A | grep 'cpu_fan:' | grep -oE '[0-9]+' | head -1")
        .output()
    {
        if output.status.success() {
            if let Ok(fan_str) = String::from_utf8(output.stdout) {
                if let Ok(fan) = fan_str.trim().parse::<u32>() {
                    return Some(fan);
                }
            }
        }
    }
    None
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

fn main() {
    let mut sys = System::new_all();

    // Первое обновление для получения базовых значений
    sys.refresh_cpu_all();

    // Задержка для накопления данных (увеличена для более точных измерений)
    thread::sleep(Duration::from_millis(250));

    // Второе обновление - теперь cpu_usage() вернет корректные значения
    sys.refresh_cpu_all();

    let cpus = sys.cpus();
    let total_usage: f32 = cpus.iter().map(|cpu| cpu.cpu_usage()).sum();
    let average = if cpus.len() > 0 {
        total_usage / cpus.len() as f32
    } else {
        0.0
    };

    // Работа с графиком
    let mut history = load_history();
    let graph = create_graph(&history, average);
    history.push(average);

    // Ограничиваем размер истории
    if history.len() > 4 {
        history.drain(0..history.len() - 4);
    }
    save_history(&history);

    let temp = get_cpu_temperature();
    let temp_str = if let Some(t) = temp {
        format!(" {:.0}°C", t)
    } else {
        String::new()
    };

    let fan = get_cpu_fan_speed();
    let fan_str = if let Some(f) = fan {
        format!(" {} RPM", f)
    } else {
        String::new()
    };

    let response = Response {
        text: format!("cpu {}\n{:.1}{}{}", graph, average, temp_str, fan_str),
    };

    println!("{}", serde_json::to_string(&response).unwrap());
}
