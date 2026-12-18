"""tools/crafting_helper/price_feed.py: the one-request probe of GGG's Currency Exchange feed, with no network.

Every answer here is written for its test: the sender is injected, and the
real sender is exercised against a fake connection class. The module opens
no socket; `setUpModule` makes any attempt to connect fail the run.

The instrument's controls come first (`Reading`): the "not ready" answer
recorded on 2026-12-17 (HTTP 404, 42 bytes, for the id asked) reads as
`sticky`, HTTP 200 with a market reads as `replaced`, and everything else
reads as `not-established`, each with its negative control beside it. The
rest holds the request to its rules: one GET, HTTPS and the feed's host
only, no redirect followed, gzip accepted, the app's own User-Agent and no
other header about the machine, an unfinished or odd hour refused before
anything is sent, and the body kept only in a folder outside every git
checkout.
"""
import contextlib
import datetime
import gzip
import io
import json
import re
import socket
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from tools import force_rmtree  # noqa: E402
from tools.crafting_helper import price_feed  # noqa: E402
from tools.quest_tracker.poe2db import ToolError  # noqa: E402

EP_NET = ROOT / "apps" / "shared" / "crates" / "ep-net" / "src" / "lib.rs"
CH_PRICES = ROOT / "apps" / "crafting-helper" / "crates" / "ch-app" / "src" / "prices.rs"

# The hour the probe is for: 2026-12-17 17:00 UTC.
HOUR = 1797526800
# A day later: the hour ended long ago.
NOW = datetime.datetime(2026, 12, 18, 12, 0, 0, tzinfo=datetime.timezone.utc)
# The "not ready" answer as it was recorded for that id: 42 bytes.
NOT_READY = b'{"next_change_id":1797526800,"markets":[]}'

_patch = None


def setUpModule():
    global _patch
    _patch = mock.patch.object(socket.socket, "connect",
                               side_effect=AssertionError("this test module must not open a socket"))
    _patch.start()


def tearDownModule():
    _patch.stop()


def _market(league="Standard", pair=("Metadata/Items/Currency/A", "Metadata/Items/Currency/B")):
    """One market shaped as GGG's reference describes it, with invented ids and volumes."""
    return {"league": league, "market_id": "|".join(pair), "market_pair": list(pair),
            "volume_traded": {pair[0]: 10, pair[1]: 20}, "lowest_stock": {pair[0]: 1, pair[1]: 2},
            "highest_stock": {pair[0]: 3, pair[1]: 4}, "lowest_ratio": {pair[0]: 1, pair[1]: 2},
            "highest_ratio": {pair[0]: 1, pair[1]: 3}}


def _u64_const(source, name):
    """The value of `pub const <name>: u64` in Rust `source`, declared once.

    Its expression may hold numbers, `*`, `+` and other `u64` constants of
    the same file, each declared once; anything else fails the test.
    """
    found = re.findall(r"pub const " + name + r": u64 = ([^;]+);", source)
    if len(found) != 1:
        raise AssertionError(f"{name} is declared {len(found)} times, not once")
    expr = found[0]
    for other in set(re.findall(r"\b[A-Z][A-Z0-9_]*\b", expr)):
        expr = re.sub(r"\b" + other + r"\b", str(_u64_const(source, other)), expr)
    expr = expr.replace("_", "")
    if not re.fullmatch(r"[0-9 *+]+", expr):
        raise AssertionError(f"{name} = {found[0]} is not a sum or product of numbers")
    total = 0
    for term in expr.split("+"):
        product = 1
        for factor in term.split("*"):
            product *= int(factor)
        total += product
    return total


def _feed(markets, change=HOUR + 3600):
    return json.dumps({"next_change_id": change, "markets": markets}).encode("utf-8")


class Sender:
    """A sender that answers what the test wrote and records every call."""

    def __init__(self, status=200, headers=(), body=b"", error=None):
        self.answer = (status, list(headers), body)
        self.error = error
        self.calls = []

    def __call__(self, url, headers):
        self.calls.append((url, dict(headers)))
        if self.error is not None:
            raise self.error
        return self.answer


def _probe(sender, hour=HOUR, now=NOW, save=None):
    out = io.StringIO()
    word = price_feed.probe(hour, sender=sender, now=lambda: now, save=save, out=out)
    return word, out.getvalue()


class Reading(unittest.TestCase):
    """The controls: which answers read as which word."""

    def test_not_ready_answer_is_sticky(self):
        self.assertEqual(len(NOT_READY), 42)
        self.assertEqual(price_feed.reading(HOUR, 404, NOT_READY), "sticky")
        word, text = _probe(Sender(404, [("Content-Length", "42"), ("Cache-Control", "max-age=31535991")],
                                   NOT_READY))
        self.assertEqual(word, "sticky")
        self.assertIn("status: 404", text)
        self.assertIn("markets: 0", text)
        self.assertEqual(text.count("probe: "), 1)
        self.assertTrue(text.rstrip().endswith("probe: sticky"))

    def test_answer_with_markets_is_replaced(self):
        body = _feed([_market("Standard"), _market("Hardcore"), _market("Standard", ("X", "Y"))])
        self.assertEqual(price_feed.reading(HOUR, 200, body), "replaced")
        # As the feed sends it: gzip on the wire.
        headers = [("Content-Encoding", "gzip"), ("Vary", "Accept-Encoding"), ("Expires", "x"),
                   ("Request-Id", "abc")]
        word, text = _probe(Sender(200, headers, gzip.compress(body)))
        self.assertEqual(word, "replaced")
        self.assertIn("next_change_id: %d" % (HOUR + 3600), text)
        self.assertIn("markets: 3", text)
        self.assertIn("leagues: 2", text)
        self.assertIn("body decompressed: %d bytes" % len(body), text)
        self.assertIn("header: Content-Encoding: gzip", text)
        # A header that bears on neither caching nor size is not printed.
        self.assertNotIn("Request-Id", text)
        # One market is enough.
        self.assertEqual(price_feed.reading(HOUR, 200, _feed([_market()])), "replaced")

    def test_anything_else_is_not_established(self):
        one = _feed([_market()])
        cases = {
            "another status with the not-ready body": (200, NOT_READY),
            "a 200 with no market": (200, _feed([])),
            "a 404 with markets": (404, one),
            "a not-ready body for another id": (404, b'{"next_change_id":1797523200,"markets":[]}'),
            "a not-ready body with something more in it": (404, b'{"next_change_id":1797526800,"markets":[],"x":1}'),
            "a 404 page": (404, b"<html>Not Found</html>"),
            "an empty 404": (404, b""),
            "a redirect": (302, b""),
            "a redirect carrying markets": (301, one),
            "rate limited": (429, b'{"error":{"code":3,"message":"Rate limit exceeded"}}'),
            "a server error": (503, one),
            "not json": (200, b"\xff\xfe not json"),
            "json of another shape": (200, b'[{"league":"Standard"}]'),
            "no markets key": (200, b'{"next_change_id":1797526800}'),
            "markets not a list": (200, b'{"next_change_id":1797526800,"markets":{"a":1}}'),
            "markets that are not objects": (200, b'{"next_change_id":1797526800,"markets":[1]}'),
            "no next_change_id": (200, b'{"markets":[{"league":"Standard"}]}'),
            "no answer at all": (None, None),
            "a status and no body": (200, None),
        }
        for name, (status, body) in cases.items():
            with self.subTest(name):
                self.assertEqual(price_feed.reading(HOUR, status, body), "not-established")
        for word in ("sticky", "replaced", "not-established"):
            self.assertIn(word, price_feed.READINGS)
        self.assertEqual(len(price_feed.READINGS), 3)

    def test_an_answer_the_tool_cannot_decode_is_not_established(self):
        body = _feed([_market()])
        for name, headers, wire in (
                ("says gzip and is not", [("Content-Encoding", "gzip")], body),
                ("an encoding not asked for", [("Content-Encoding", "br")], body),
        ):
            with self.subTest(name):
                word, text = _probe(Sender(200, headers, wire))
                self.assertEqual(word, "not-established")
                self.assertIn("unreadable", text)

    def test_no_answer_at_all_is_not_established_and_says_so(self):
        sender = Sender(error=OSError("connection refused"))
        out = io.StringIO()
        with self.assertRaises(ToolError) as caught:
            price_feed.probe(HOUR, sender=sender, now=lambda: NOW, out=out)
        self.assertIn("no HTTP answer", str(caught.exception))
        self.assertIn("probe: not-established", out.getvalue())
        # The tool itself never asks twice.
        self.assertEqual(len(sender.calls), 1)

    def test_a_redirect_is_reported_and_never_followed(self):
        sender = Sender(302, [("Location", "https://example.invalid/elsewhere")], b"")
        word, text = _probe(sender)
        self.assertEqual(word, "not-established")
        self.assertIn("status: 302", text)
        self.assertIn("header: Location: https://example.invalid/elsewhere", text)
        self.assertEqual(len(sender.calls), 1)


class Request(unittest.TestCase):
    """What is sent, where, and when nothing is."""

    def test_only_the_feed_host_is_asked(self):
        sender = Sender(404, [], NOT_READY)
        _probe(sender)
        self.assertEqual([url for url, _ in sender.calls],
                         ["https://web.poecdn.com/api/currency-exchange/poe2/1797526800"])
        self.assertEqual(price_feed.feed_url(HOUR), sender.calls[0][0])
        self.assertEqual(price_feed.FEED_HOST, "web.poecdn.com")
        # The real sender refuses every other address before it makes a connection.
        made = []
        with mock.patch.object(price_feed.http.client, "HTTPSConnection",
                               side_effect=lambda *a, **k: made.append(a)):
            for url in ("http://web.poecdn.com/api/currency-exchange/poe2/1797526800",
                        "https://www.pathofexile.com/api/currency-exchange/poe2/1797526800",
                        "https://web.poecdn.com.example.invalid/api/currency-exchange/poe2/1797526800",
                        "https://web.poecdn.com@example.invalid/api/currency-exchange/poe2/1797526800",
                        "https://example.invalid/"):
                with self.subTest(url):
                    with self.assertRaises(ToolError):
                        price_feed.https_sender(url, price_feed.request_headers())
        self.assertEqual(made, [])

    def test_the_real_sender_sends_one_get_and_follows_no_redirect(self):
        seen = []

        class Response:
            status = 302

            def getheaders(self):
                return [("Location", "https://example.invalid/elsewhere")]

            def read(self, amount=None):
                return b""

        class Connection:
            def __init__(self, host, **kwargs):
                seen.append(("connect", host, kwargs.get("timeout")))

            def request(self, method, path, headers=None):
                seen.append(("request", method, path, dict(headers)))

            def getresponse(self):
                return Response()

            def close(self):
                seen.append(("close",))

        with mock.patch.object(price_feed.http.client, "HTTPSConnection", Connection):
            status, headers, body = price_feed.https_sender(price_feed.feed_url(HOUR),
                                                            price_feed.request_headers())
        self.assertEqual((status, body), (302, b""))
        self.assertEqual(seen, [
            ("connect", "web.poecdn.com", price_feed.TIMEOUT_SECONDS),
            ("request", "GET", "/api/currency-exchange/poe2/1797526800",
             {"User-Agent": "ExilePact2-crafting-helper", "Accept-Encoding": "gzip"}),
            ("close",),
        ])

    def test_an_unfinished_or_odd_hour_is_refused(self):
        hour_start = datetime.datetime(2026, 12, 17, 17, 0, 0, tzinfo=datetime.timezone.utc)
        self.assertEqual(int(hour_start.timestamp()), HOUR)
        refused = {
            "not a whole hour": (HOUR + 1, NOW),
            "half an hour in": (HOUR + 1800, NOW),
            "still running": (HOUR, hour_start + datetime.timedelta(minutes=47)),
            "ended a second ago": (HOUR, hour_start + datetime.timedelta(hours=1, seconds=1)),
            "ended 59 minutes 59 seconds ago": (HOUR, hour_start + datetime.timedelta(hours=2, seconds=-1)),
            "in the future": (HOUR + 3600 * 24 * 30, NOW),
            "zero": (0, NOW),
            "negative": (-3600, NOW),
        }
        for name, (hour, now) in refused.items():
            with self.subTest(name):
                sender = Sender(404, [], NOT_READY)
                with self.assertRaises(ToolError):
                    _probe(sender, hour=hour, now=now)
                self.assertEqual(sender.calls, [], "a refused id must send nothing")
        # The control: the same hour, ended exactly an hour ago, is asked.
        sender = Sender(404, [], NOT_READY)
        _probe(sender, now=hour_start + datetime.timedelta(hours=2))
        self.assertEqual(len(sender.calls), 1)
        # The command line refuses an id that is not digits, and sends nothing.
        for text in ("17975268OO", "1797526800.0", "-1797526800", " 1797526800", ""):
            with self.subTest(text):
                with self.assertRaises(ToolError):
                    price_feed.parse_hour(text)
        sender = Sender(404, [], NOT_READY)
        with contextlib.redirect_stderr(io.StringIO()) as err, contextlib.redirect_stdout(io.StringIO()):
            code = price_feed.main(["probe", str(HOUR + 60)], sender=sender, now=lambda: NOW)
        self.assertEqual((code, sender.calls), (1, []))
        self.assertIn("not the start of an hour", err.getvalue())

    def test_user_agent_is_the_apps(self):
        found = re.findall(r'pub const CRAFTING_HELPER_USER_AGENT: &str = "([^"]+)";',
                           EP_NET.read_text(encoding="utf-8"))
        self.assertEqual(len(found), 1, "ep-net declares the crafting helper's User-Agent once")
        self.assertEqual(price_feed.USER_AGENT, found[0])
        sender = Sender(404, [], NOT_READY)
        _probe(sender)
        # The User-Agent, that gzip is welcome, and nothing else.
        self.assertEqual(sender.calls[0][1], {"User-Agent": found[0], "Accept-Encoding": "gzip"})

    def test_the_app_and_ep_net_wait_as_long_as_the_tool(self):
        # The app's margin (`ch-app`'s `ASK_AFTER_END`) and the one `ep-net`
        # holds where the request is built (`EXCHANGE_SETTLE`) are this
        # tool's `SETTLE_SECONDS`: an hour.
        self.assertEqual(price_feed.SETTLE_SECONDS, 3600)
        for path, name in ((CH_PRICES, "ASK_AFTER_END"), (EP_NET, "EXCHANGE_SETTLE")):
            with self.subTest(name):
                self.assertEqual(_u64_const(path.read_text(encoding="utf-8"), name),
                                 price_feed.SETTLE_SECONDS)

    def test_one_request_per_run(self):
        sender = Sender(200, [], _feed([_market()]))
        with contextlib.redirect_stdout(io.StringIO()) as out:
            code = price_feed.main(["probe", str(HOUR)], sender=sender, now=lambda: NOW)
        self.assertEqual(code, 0)
        self.assertEqual(len(sender.calls), 1)
        text = out.getvalue()
        self.assertIn("asked: 2026-12-18 12:00:00 UTC", text)
        self.assertIn("probe: replaced", text)
        # No HTTP answer: exit 1, and still one request.
        sender = Sender(error=TimeoutError("timed out"))
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            code = price_feed.main(["probe", str(HOUR)], sender=sender, now=lambda: NOW)
        self.assertEqual((code, len(sender.calls)), (1, 1))


class Saving(unittest.TestCase):
    """The body stays out of every repository."""

    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp(prefix="ep2-price-feed-"))
        self.addCleanup(force_rmtree.force_rmtree, self.tmp)

    def test_body_is_never_saved_in_a_checkout(self):
        body = _feed([_market()])
        # Inside this checkout: refused before anything is sent.
        inside = ROOT / "docs" / "crafting-helper" / "never-made"
        sender = Sender(200, [], body)
        with self.assertRaises(ToolError) as caught:
            _probe(sender, save=inside)
        self.assertIn("inside the git checkout", str(caught.exception))
        self.assertEqual(sender.calls, [])
        self.assertFalse(inside.exists())
        # Inside any checkout, a worktree's `.git` file included.
        tree = self.tmp / "tree"
        (tree / "sub").mkdir(parents=True)
        (tree / ".git").write_text("gitdir: elsewhere\n", encoding="utf-8")
        with self.assertRaises(ToolError):
            _probe(sender, save=tree / "sub")
        self.assertEqual(sender.calls, [])
        self.assertEqual(sorted(p.name for p in (tree / "sub").iterdir()), [])
        # With no folder given the body is not kept anywhere: nothing is written.
        plain = self.tmp / "plain"
        plain.mkdir()
        word, text = _probe(sender)
        self.assertEqual(word, "replaced")
        self.assertNotIn("saved", text)
        self.assertEqual(list(plain.iterdir()), [])
        # The control: a folder outside every checkout gets the body.
        word, text = _probe(Sender(200, [("Content-Encoding", "gzip")], gzip.compress(body)), save=plain)
        self.assertEqual((plain / ("cx-%d.json" % HOUR)).read_bytes(), body)
        self.assertIn("saved the body", text)


if __name__ == "__main__":
    unittest.main()
