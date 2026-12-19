use needy::runner::Runner;

pub(super) fn result_queue_stalled(game: &needy::game::Game, feed: Option<&super::PokeFeed>) -> bool {
    if game.tweet_queue.is_empty() { return false; }
    if !game.windows.is_app_open("Result") { return true; }
    feed.is_some_and(|feed| game.tweet_queue.iter().all(|(id, public, _)| {
        feed.births.contains_key(&(id.clone(), *public))
    }))
}

#[test]
fn staged_action_can_finish_after_result_closes_or_repeats_a_post() {
    let mut game = needy::game::Game::new();
    let mut feed = super::PokeFeed::default();
    let post = ("Tweet180".to_owned(), true, 18);
    game.tweet_queue.push(post.clone());
    game.windows.new_window("Result", false);
    assert!(!result_queue_stalled(&game, None));
    assert!(!result_queue_stalled(&game, Some(&feed)));
    game.windows.minimize("Result");
    assert!(result_queue_stalled(&game, Some(&feed)));
    game.windows.touched("Result");
    feed.births.insert((post.0.clone(), true), 1.0);
    assert!(result_queue_stalled(&game, Some(&feed)));
    game.tweet_queue.push((post.0.clone(), false, 18));
    assert!(!result_queue_stalled(&game, Some(&feed)));
    game.windows.close_app("Result");
    assert!(result_queue_stalled(&game, None));
    assert_eq!(game.shoot_all_tweets().len(), 2);
    assert!(!result_queue_stalled(&game, None));
}

pub(super) fn open_broadcast(g: &mut needy::game::Game) {
    g.windows.close_app("Login");
    g.windows.new_window("Broadcast", false);
    g.windows.uncloseable("Broadcast");
    g.windows.unmovable("Broadcast");
}

pub(super) fn enq(r: &mut Runner, q: &mut Vec<String>, n: &str) {
    if n == "Ending_Needy" || (n.starts_with("Ending_") && needy::ending_script::Playback::start(n).is_some()) {
        q.push(n.to_string());
    } else {
        r.enqueue(n);
    }
}

pub(super) fn action_block_text(b: needy::game::ActionBlock) -> String {
    use needy::game::ActionBlock::*;
    match b {
        Invisible => "Это действие сейчас недоступно".into(),
        Ending => "Идёт концовка".into(),
        AwaitingTimePass => "Сначала нажмите уведомление «дальше»".into(),
        Moved => "Действие уже выполняется".into(),
        UnknownCommand => "Нет такой команды".into(),
    }
}

#[derive(Debug, Clone, Default)]
pub(super) struct ActionPost {
    pub(super) due: u64,
    pub(super) tweet: String,
    pub(super) hinted: Vec<String>,
    pub(super) timepass: bool,

    pub(super) ending: Option<String>,

    pub(super) love_step: bool,
}



#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct NadeTask {
    pub(super) id: String,
    pub(super) seen: u32,
    pub(super) need: u32,
}

impl NadeTask {
    pub(super) fn new(id: &str) -> Self {

        Self { id: id.to_string(), seen: 0, need: 3 }
    }


    pub(super) fn nade(&mut self) -> bool {
        if self.seen >= self.need {
            return false;
        }
        self.seen += 1;
        self.seen >= self.need
    }
}

pub(super) fn tutorial_holds_turn(event: &str) -> bool {
    matches!(event, "Scenario_loop1_day0_night" | "Scenario_loop1_day0_night_AfterLogin" | "Scenario_loop1_day0_night_AfterHaisin" | "Scenario_loop1_day1_day")
}

pub(super) fn is_love_action(id: &str) -> bool {
    matches!(id, "PlayMakeLove" | "PlayKimeLove")
}


pub(super) fn is_nade_action(id: &str) -> bool {
    matches!(id, "PlayIchatukuIchatuku" | "PlayIchatukuKizu")
}



pub(super) fn is_badtrip_od(id: &str) -> bool {
    matches!(id, "OkusuriDaypassOverdoseY1" | "OkusuriPuronOverdoseY2" | "OkusuriHiPuronOverdoseY3")
}
