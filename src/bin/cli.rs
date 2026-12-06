use needy::game::Game;
use needy::status::StatusType::*;
use std::io::{self, BufRead, Write};

fn main() {
    let mut g = Game::new();
    println!("NEEDY GIRL OVERDOSE (Rust, консоль). Команды: <id действия> | list | day | quit");
    let stdin = io::stdin();
    loop {
        println!(
            "День {} часть {} | подписчики {} стресс {} любовь {} ями {}",
            g.status.get(DayIndex), g.status.get(DayPart), g.status.get(Follower),
            g.status.get(Stress), g.status.get(Love), g.status.get(Yami)
        );
        print!("> ");
        io::stdout().flush().unwrap();
        let mut line = String::new();
        if stdin.lock().read_line(&mut line).unwrap() == 0 { break; }
        match line.trim() {
            "quit" => break,
            "list" => for c in &g.cmds { println!("{:<28} {} / {}", c.id, c.label_en, c.label_jp); },
            "day" => {
                g.pass_day();
                if g.status.get(DayIndex) > 30 { println!("Концовка: {:?}", g.choose_ending()); break; }
            }
            id => match g.execute_action(id) {
                Some(r) => println!("{:?}", r),
                None => println!("нельзя"),
            },
        }
    }
}
