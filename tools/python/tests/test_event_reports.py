import unittest
from hashlib import sha256
from pathlib import Path
import tempfile
from unittest.mock import patch

from tools.python.checks.check_event_reports import check_report
from tools.python.extractors.event_report import REVIEWED, classify, save_report
from tools.python.extractors.extract_event_branches import Report, parse_ops


class EventReports(unittest.TestCase):
    def test_adjacent_subscriptions_keep_each_callback_once(self):
        body = """ObserveEveryValueChanged(x => x._tweetQueue.Count).Subscribe(x =>
{
    PlaySeByType(SoundType.First);
});
ObserveEveryValueChanged(x => x._notiferParent.childCount).Subscribe(x =>
{
    PlaySeByType(SoundType.Second);
});"""
        report = Report()
        self.assertEqual(
            parse_ops(body, set(), "Event", "option", report),
            [
                ["drain", "tweets"],
                ["se", "First"],
                ["drain", "notifications"],
                ["se", "Second"],
            ],
        )
        self.assertFalse(report.lines)

    def test_unknown_branch_in_reviewed_event_stays_visible(self):
        rows = [("Event_Kurorekishi", "new option: unexpected operation")]
        self.assertEqual(classify("branches", rows, {}), (rows, []))

    def test_repeated_operation_is_not_silently_removed(self):
        rows = [("NewEvent", "unexpected operation")] * 2
        self.assertEqual(classify("ops", rows, {}), (rows, []))

    def test_only_exact_source_and_ordered_diagnostics_match(self):
        event = "Event_Kurorekishi"
        rows = [(event, "first"), (event, "second")]
        digest = sha256(b"source\nfirst\nsecond").hexdigest()[:24]
        with patch.dict(REVIEWED["branches"], {event: (digest,)}):
            self.assertEqual(classify("branches", rows, {event: "source"}), ([], [(event, 2)]))
            for changed in (rows[::-1], rows[:1], rows + rows[:1], rows + [(event, "new")]):
                self.assertEqual(classify("branches", changed, {event: "source"}), (changed, []))
            self.assertEqual(classify("branches", rows, {event: "changed"}), (rows, []))
            self.assertEqual(classify("ops", rows, {event: "source"}), (rows, []))

    def test_report_requires_a_passing_test_and_preserves_new_rows(self):
        event = "Event_Dialog"
        test = "dialog_all_replies_apply_stress_and_publish_once_before_tweet_drain"
        digest = sha256(b"source\nold").hexdigest()[:24]
        with tempfile.TemporaryDirectory() as tmp, patch.dict(REVIEWED["ops"], {event: (digest,)}):
            path = Path(tmp) / "report.txt"
            with patch.object(Path, "read_text", return_value="source"):
                self.assertEqual(save_report(path, "ops", [(event, "old")]), 0)
            skip = "dialog_skips_one_wait_at_a_time_around_tweet_drain"
            check_report(path, 1, [test, skip])
            with self.assertRaisesRegex(SystemExit, skip):
                check_report(path, 1, [test])
            for passed in ([skip], [test, test, skip]):
                with self.assertRaisesRegex(SystemExit, test):
                    check_report(path, 1, passed)
            with patch.object(Path, "read_text", return_value="source"), patch("sys.stderr"):
                self.assertEqual(save_report(path, "ops", [(event, "old"), (event, "new")]), 2)
            self.assertIn("Event_Dialog: new", path.read_text(encoding="utf-8"))
            with self.assertRaisesRegex(SystemExit, "Event_Dialog: new"):
                check_report(path, 1, [test])
