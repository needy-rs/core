use needy::windows::Windows;

pub(super) fn prompt(windows: &mut Windows, touched: &mut bool, pick: Option<usize>) -> bool {
    if !*touched {
        if windows.is_app_open("Jine") {
            windows.touched("Jine");
        }
        *touched = true;
    }
    pick == Some(0)
}

#[test]
fn horror_day29_prompts_match_source_and_focus_once() {
    use needy::{dialogue::Step, game::Game, runner::Runner};

    let source = std::fs::read_to_string("decomp/ngov3/Scenario_horror_day5_day.cs").unwrap();
    let expected: Vec<_> = source.lines().filter_map(|line| {
        let (_, option) = line.split_once("StartOption(new List<JineType> { JineType.")?;
        option.strip_suffix(" });")
    }).collect();
    assert_eq!(expected.len(), 5);
    let mut g = Game::new();
    let mut runner = Runner::new();
    runner.enqueue("Scenario_horror_day5_day");
    runner.start_next(&mut g).unwrap();
    let mut touched = false;
    let mut replies = Vec::new();
    while let Some(Step::Say(line)) = runner.current.as_ref().unwrap().dialogue.as_ref().unwrap().current().cloned() {
        if line.id.ends_with("_pi") {
            g.windows.new_window("Jine", false);
            g.windows.new_window("Webcam", false);
            g.windows.touched("Webcam");
            assert!(!g.windows.is_app_active("Jine"));
            assert!(!prompt(&mut g.windows, &mut touched, None));
            assert!(g.windows.is_app_active("Jine"));
            g.windows.touched("Webcam");
            assert!(!prompt(&mut g.windows, &mut touched, Some(1)));
            assert!(g.windows.is_app_active("Webcam"));
            assert!(prompt(&mut g.windows, &mut touched, Some(0)));
            replies.push(line.id.clone());
        } else {
            touched = false;
        }
        if line.id != "Ending_KowaiInternet_Day5_LINE023_pi" {
            runner.fire_line_branch(&mut g, &line.id);
        }
        assert!(runner.advance());
    }
    assert_eq!(replies, expected);
    g.windows.minify_app("Jine");
    assert!(!prompt(&mut g.windows, &mut false, None));
    assert!(!g.windows.is_app_open("Jine"));
}
