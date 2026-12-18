
use ara1595::{grafico, json, nucleo, web};
fn main() {
    let args: Vec<String> = std::env::args().skip(1).filter(|x| !x.starts_with("--lang")).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--version") => println!("ara1595 1.0.0"),
        Some("demo") => println!("{}", nucleo::to_json(&nucleo::analyze(&nucleo::demo_input()))),
        Some("chronology") => {
            let data = std::fs::read_to_string(&args[1]).expect("read example");
            let parsed = json::parse(&data).expect("parse json");
            println!("{}", nucleo::to_json(&nucleo::analyze(&parsed)));
        }
        Some("grafico") => {
            let s = grafico::grafico(&nucleo::analyze(&nucleo::demo_input()));
            if args.len() > 1 { std::fs::write(&args[1], s).expect("write grafico"); } else { print!("{}", s); }
        }
        Some("serve") => web::serve(15950),
        _ => println!("usage: ara1595 demo|chronology <file.json>|grafico [path]|serve|--version"),
    }
}
