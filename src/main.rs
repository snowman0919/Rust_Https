use std::sync::{
    atomic::{AtomicI32, AtomicBool, Ordering},
    Arc,
};
use std::thread;
use std::io::{self, Write};
use std::time::{Duration, Instant};
use reqwest;

static N: AtomicI32 = AtomicI32::new(0);

fn http_r(url: &str, id: usize) -> Result<(), reqwest::Error> {
    let response = reqwest::blocking::get(url)?;
    
    if response.status().is_success() {
        N.fetch_add(1, Ordering::SeqCst);
        println!("Thread {}: Status {}", id, response.status());
    } else {
        println!("Request failed with status: {}", response.status());
    }
    Ok(())
}

fn set_target() -> String {
    loop {
        print!("Target domain: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        
        io::stdin().read_line(&mut input)
            .expect("입력을 읽지 못했습니다.");
        
        let target = input.trim();

        if target.len() >= 8 {
            if target.starts_with("http://") || target.starts_with("https://") {
                return target.to_string();
            } else {
                println!("URL은 http:// 또는 https://로 시작해야 합니다.");
            }
        } else {
            println!("잘못된 입력입니다 (너무 짧음). 다시 입력하세요.");
        }
    }
}

fn main() {
    let thread_count: usize = 100;
    let run_seconds: u64 = 10;
    
    let target_url = set_target();
    
    let target_shared = Arc::new(target_url); 

    let stop = Arc::new(AtomicBool::new(false));
    let start = Instant::now();

    let mut handles = Vec::new();

    for id in 0..thread_count {
        let stop = Arc::clone(&stop);
        let target = Arc::clone(&target_shared);

        let handle = thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                if let Err(e) = http_r(&target, id) {
                    eprintln!("Thread {} Error: {}", id, e);
                }
            }
        });
        handles.push(handle);
    }

    while start.elapsed() < Duration::from_secs(run_seconds) {
        thread::sleep(Duration::from_millis(50));
    }

    println!("Stopping threads...");
    stop.store(true, Ordering::Relaxed);

    for h in handles {
        h.join().unwrap();
    }
    
    println!("Done.");
    println!("{}개의 요청 전송됨!", N.load(Ordering::SeqCst));
}