use serde::Serialize;
use serde_json;
use sysinfo::System;
use std::thread;
use std::time::Duration;

#[derive(Serialize)]
struct Response {
    text: String,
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


    let response = Response {
        text: format!("CPU: {:.1}%", average),
    };

    println!("{}", serde_json::to_string(&response).unwrap());
}
