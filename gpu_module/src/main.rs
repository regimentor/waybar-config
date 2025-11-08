use serde::Serialize;
use serde_json;
use std::process::Command;

#[derive(Serialize)]
struct Response {
    text: String,
}

fn get_nvidia_gpu_usage() -> Option<f32> {
    let output = Command::new("nvidia-smi")
        .args(&["--query-gpu=utilization.gpu", "--format=csv,noheader,nounits"])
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

    let response = Response {
        text: format!("GPU: {:.1}%", usage),
    };

    println!("{}", serde_json::to_string(&response).unwrap());
}

