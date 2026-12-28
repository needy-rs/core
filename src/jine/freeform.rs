#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FreeformPrompt {
    Suki10,
    Fetish,
    Haiku,
    Instead,
    KuroFirst,
    KuroSecond,
    StressFollow,
    YamiSuki,
    Yandeiru,
}

#[derive(Debug, PartialEq, Eq)]
pub struct FreeformReply {
    pub delay_ms: u32,
    pub lines: &'static [&'static str],
    pub stress: i32,
    pub after_ms: u32,
    pub tweet_body: bool,
}

impl FreeformPrompt {
    pub const SUKI10_WINDOW_MS: u64 = 6000;

    pub fn after_line(id: &str) -> Option<Self> {
        Some(match id {
            "Event_Suki10_JINE001" => Self::Suki10,
            "Event_Fetish_JINE001" => Self::Fetish,
            "Event_Haikuwoyome_JINE001" => Self::Haiku,
            "Event_Instead_JINE001" => Self::Instead,
            "Event_Kurorekisi001" => Self::KuroFirst,
            "Event_Kurorekisi005" => Self::KuroSecond,
            "StHi_FollowHi1_003" => Self::StressFollow,
            "YamiHi_SukiHi4_001" => Self::YamiSuki,
            "Event_Yandeiru013" => Self::Yandeiru,
            _ => return None,
        })
    }

    pub fn open_delay_ms(self) -> u32 {
        match self {
            Self::Instead => 1600,
            Self::StressFollow | Self::Yandeiru => 2200,
            _ => 0,
        }
    }

    pub fn poll(self, elapsed_since_open_ms: u64, body: Option<&str>) -> Option<FreeformReply> {
        use FreeformPrompt::*;
        let reply = |delay_ms, lines, stress| FreeformReply {
            delay_ms,
            lines,
            stress,
            after_ms: if self == StressFollow { 2200 } else { 0 },
            tweet_body: self == Instead,
        };
        if self == YamiSuki && elapsed_since_open_ms >= 6000 {
            return Some(reply(0, &["YamiHi_SukiHi4_005", "YamiHi_SukiHi4_006"], 2));
        }
        if self == Suki10 && elapsed_since_open_ms >= Self::SUKI10_WINDOW_MS {
            return Some(reply(0, &["Event_Suki10_JINE002"], 0));
        }
        let body = body.filter(|s| !s.is_empty())?;
        Some(match self {
            Suki10 => return None,
            Fetish => reply(0, &["Event_Fetish_JINE002"], -1),
            Haiku => reply(1100, &["Event_Haikuwoyome_JINE002"], -2),
            Instead => reply(1600, &["Event_Instead_JINE002"], -2),
            StressFollow => reply(2200, &["StHi_FollowHi1_004"], -1),
            KuroFirst => reply(
                1100,
                &[
                    "Event_Kurorekisi002",
                    "Event_Kurorekisi003",
                    "Event_Kurorekisi004",
                    "Event_Kurorekisi005",
                ],
                0,
            ),
            KuroSecond => reply(
                1100,
                &[
                    "Event_Kurorekisi006",
                    "Event_Kurorekisi007",
                    "Event_Kurorekisi008",
                    "Event_Kurorekisi009",
                ],
                0,
            ),
            YamiSuki => reply(
                0,
                &["YamiHi_SukiHi4_002", "YamiHi_SukiHi4_003", "YamiHi_SukiHi4_004"],
                -2,
            ),
            Yandeiru => {
                if matches!(body, "愛してる" | "我爱你" | "사랑해") || body.to_ascii_lowercase().contains("i love you")
                {
                    reply(2200, &["Event_Yandeiru014"], -1)
                } else {
                    reply(2200, &["Event_Yandeiru015"], 1)
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::FreeformPrompt::*;

    #[test]
    fn timeout_precedes_late_submission() {
        assert!(YamiSuki.poll(5999, Some("")).is_none());
        assert_eq!(YamiSuki.poll(5999, Some(" ")).unwrap().stress, -2);
        assert_eq!(YamiSuki.poll(6000, None).unwrap().stress, 2);
        assert_eq!(YamiSuki.poll(6001, Some("ok")), YamiSuki.poll(6000, None));
        assert!(Instead.poll(6001, None).is_none());
    }

    #[test]
    fn only_english_love_can_be_embedded() {
        for body in ["I LOVE YOU!", "愛してる", "我爱你", "사랑해"] {
            assert_eq!(Yandeiru.poll(0, Some(body)).unwrap().stress, -1);
        }
        assert_eq!(Yandeiru.poll(0, Some("愛してる!")).unwrap().stress, 1);
    }

    #[test]
    fn pc_prompts_and_reactions_resolve_in_master() {
        let line = crate::master::line();
        for id in [
            "Event_Fetish_JINE001",
            "Event_Haikuwoyome_JINE001",
            "Event_Instead_JINE001",
            "Event_Kurorekisi001",
            "Event_Kurorekisi005",
            "StHi_FollowHi1_003",
            "YamiHi_SukiHi4_001",
            "Event_Yandeiru013",
        ] {
            assert!(line.find(id).is_some(), "{id}");
            let prompt = super::FreeformPrompt::after_line(id).unwrap();
            for response in [
                prompt.poll(0, Some("ok")),
                prompt.poll(0, Some("愛してる")),
                prompt.poll(6000, None),
            ]
            .into_iter()
            .flatten()
            {
                for id in response.lines {
                    assert!(line.find(id).is_some(), "{id}");
                }
            }
        }
    }
}
