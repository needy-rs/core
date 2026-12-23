import argparse
import json
import re
from pathlib import Path


AUDIO = {"PlaySeByType": "se", "PlayBgmByType": "bgm", "StopByType": "stop"}
CALL = re.compile(
    r"AudioManager\.Instance\.(PlaySeByType|PlayBgmByType|StopByType)\(SoundType\.(\w+)"
    r"|<WebCamManager>\.Instance\.(\w+)\(([^)]*)\)"
    r"|NgoEvent\.DelaySkippable\(([^)]*)\)"
    r"|UniTask\.Delay\((\d+)\)"
    r"|\.Yusayusa\(\)"
)
TWEET = re.compile(r"TweetFetcher\.CommandTweet\(CommandType\.(\w+),\s*CommandResult\.(\w+)\)")


def operations(source, play_action):
    for match in CALL.finditer(source):
        audio, sound, webcam, arg, delay, fixed_delay = match.groups()
        if audio:
            yield {"op": AUDIO[audio], "id": sound}
        elif webcam:
            yield {"op": "webcam", "fn": webcam, "arg": arg}
        elif delay is not None:
            yield {"op": "wait", "arg": delay}
        elif fixed_delay:
            if play_action:
                yield {"op": "wait", "arg": fixed_delay}
        elif play_action:
            yield {"op": "yusayusa"}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--out-dir", type=Path, default=Path("data"))
    output = parser.parse_args().out_dir
    events = {}
    tweets = {}
    for path in sorted(Path("decomp/ngov3").glob("Action_*.cs")):
        source = path.read_text(encoding="utf-8")
        events[path.stem] = list(operations(source, path.stem.startswith("Action_Play")))
        pairs = TWEET.findall(source)
        if pairs:
            tweets[path.stem.removeprefix("Action_")] = pairs
    if not events or not tweets:
        raise SystemExit("Missing actions or command tweets in decomp/ngov3/Action_*.cs")
    output.mkdir(parents=True, exist_ok=True)
    for name, table in (("action_events", events), ("action_tweets", tweets)):
        (output / f"{name}.json").write_text(json.dumps(table), encoding="utf-8")


if __name__ == "__main__":
    main()
