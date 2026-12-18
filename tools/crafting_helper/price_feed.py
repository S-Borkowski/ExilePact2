"""GGG's Currency Exchange feed, asked once: does its "not ready" answer stay cached?

Developer-only. The app asks the feed through `ep-net`; this tool exists for
one measurement and is not part of the app:

    py -3 -m tools.crafting_helper.price_feed probe <id> [--save DIR]

`<id>` is the unix time an hour starts at. `probe` sends exactly one GET to
the feed's documented address for that hour
(`https://web.poecdn.com/api/currency-exchange/poe2/<id>`): HTTPS and that
host only, no redirect followed, no proxy from the environment, gzip
accepted, and the User-Agent the app itself sends (`USER_AGENT`, held equal
to `CRAFTING_HELPER_USER_AGENT` of `apps/shared/crates/ep-net/src/lib.rs` by
a test). Nothing else about the machine or the person is sent.

It refuses, before any request, an id that is not a whole hour and an hour
that ended less than an hour ago. The second refusal matters: on 2026-12-17
an hour that was still running answered HTTP 404 with a year-long
`Cache-Control`, already held by the CDN's parent cache, so asking early may
leave that answer cached for other people.

It prints the UTC time of the request, the status, the headers that bear on
caching and size, the body's size on the wire and decompressed,
`next_change_id`, how many markets and leagues the body holds, and one word:

- `replaced`: HTTP 200 with at least one market;
- `sticky`: HTTP 404 whose body is the feed's own "not ready" JSON for the
  id asked (`{"next_change_id":<id>,"markets":[]}`);
- `not-established`: anything else: another status (a redirect among them),
  a body that is not the feed's JSON, a 200 with no market, a "not ready"
  body for another id, or no answer at all.

The word is one observation at one CDN edge at one moment. An HTTP answer of
any status is final: do not ask again to get a different word. The body is
kept only with `--save DIR`, and never inside a git checkout: the feed's
answers stay outside every repository.

Exit status: 0 when an HTTP answer came, 1 on a refusal or when none came.
"""
from __future__ import annotations

import argparse
import datetime as _dt
import http.client
import json
import ssl
import sys
import zlib
from pathlib import Path

from tools.quest_tracker.poe2db import ToolError, git_tree_of

FEED_HOST = "web.poecdn.com"
FEED_PATH = "/api/currency-exchange/poe2/"
FEED_URL = "https://%s%s" % (FEED_HOST, FEED_PATH)
# The app's own User-Agent, so the feed sees one client and not two.
USER_AGENT = "ExilePact2-crafting-helper"

HOUR = 3600
# An hour is asked for only when it ended at least this long ago.
SETTLE_SECONDS = HOUR
TIMEOUT_SECONDS = 60
# The decompressed body's cap, the one `ep-net` uses for the feed: about five
# times the larger of the two answers measured on 2026-12-17.
MAX_BODY = 16 * 1024 * 1024

REPLACED = "replaced"
STICKY = "sticky"
NOT_ESTABLISHED = "not-established"
READINGS = (REPLACED, STICKY, NOT_ESTABLISHED)

# The response headers that bear on caching and on size, lower case, in the
# order they are printed. A rate-limit header is printed too if one comes.
SHOWN_HEADERS = ("date", "cache-control", "expires", "age", "etag", "last-modified", "vary",
                 "akamai-cache-status", "content-type", "content-encoding", "content-length",
                 "transfer-encoding", "retry-after", "location")
SHOWN_PREFIXES = ("x-rate-limit",)


# --------------------------------------------------------------------------
# The request

def feed_url(hour: int) -> str:
    """The feed's documented address for the hour starting at `hour`."""
    return "%s%d" % (FEED_URL, hour)


def request_headers() -> dict[str, str]:
    """Every header the tool chooses: who is asking and that gzip is welcome."""
    return {"User-Agent": USER_AGENT, "Accept-Encoding": "gzip"}


def parse_hour(text: str) -> int:
    """The id as typed: decimal digits only."""
    if not isinstance(text, str) or not text.isascii() or not text.isdigit():
        raise ToolError("the id %r is not a unix time in decimal digits" % (text,))
    return int(text)


def check_hour(hour: int, now: _dt.datetime) -> None:
    """Refuse an id that is not a whole hour, or whose hour ended less than an hour ago."""
    if isinstance(hour, bool) or not isinstance(hour, int) or hour <= 0:
        raise ToolError("the id %r is not a unix time" % (hour,))
    if hour % HOUR:
        raise ToolError("the id %d is not the start of an hour (it leaves %d when divided by 3600); the feed "
                        "is keyed by whole hours" % (hour, hour % HOUR))
    ended = hour + HOUR
    age = int(now.timestamp()) - ended
    if age < SETTLE_SECONDS:
        when = _dt.datetime.fromtimestamp(ended, _dt.timezone.utc).strftime("%Y-%m-%d %H:%M:%S")
        raise ToolError("the hour %d ends at %s UTC, which is not yet an hour ago: asking for an hour that is "
                        "not ready can leave the feed's \"not ready\" answer in the CDN's cache; nothing was "
                        "sent" % (hour, when))


def https_sender(url: str, headers: dict[str, str]) -> tuple[int, list[tuple[str, str]], bytes]:
    """The real sender: one GET over HTTPS to the feed's host, no redirect followed, no proxy.

    Returns the status, the response headers and the body as it came over the
    wire (still compressed when the feed compressed it). Raises `OSError` when
    no HTTP answer came.
    """
    prefix = "https://%s/" % FEED_HOST
    if not url.startswith(prefix):
        raise ToolError("refusing to ask %s: only %s is asked" % (url, prefix))
    connection = http.client.HTTPSConnection(FEED_HOST, timeout=TIMEOUT_SECONDS,
                                             context=ssl.create_default_context())
    try:
        connection.request("GET", url[len(prefix) - 1:], headers=headers)
        response = connection.getresponse()
        body = response.read(MAX_BODY + 1)
        return response.status, response.getheaders(), body
    except http.client.HTTPException as err:
        raise OSError("no HTTP answer: %r" % (err,)) from err
    finally:
        connection.close()


# --------------------------------------------------------------------------
# Reading the answer

def decode_body(headers: list[tuple[str, str]], wire: bytes) -> bytes:
    """The body decompressed when its `Content-Encoding` is gzip, at most `MAX_BODY` bytes of it."""
    encoding = ""
    for name, value in headers:
        if name.lower() == "content-encoding":
            encoding = value.strip().lower()
    if len(wire) > MAX_BODY:
        raise ToolError("the body is larger than %d bytes on the wire" % MAX_BODY)
    if encoding in ("", "identity"):
        return wire
    if encoding != "gzip":
        raise ToolError("the body's Content-Encoding is %r, which was not asked for" % encoding)
    unpacker = zlib.decompressobj(16 + zlib.MAX_WBITS)
    try:
        body = unpacker.decompress(wire, MAX_BODY + 1)
    except zlib.error as err:
        raise ToolError("the body is not the gzip it says it is: %s" % err)
    if len(body) > MAX_BODY:
        raise ToolError("the body is larger than %d bytes decompressed" % MAX_BODY)
    return body


def parse_feed(body: bytes | None):
    """The body as the feed's JSON, a dict with an integer `next_change_id` and a `markets` list, or None."""
    if body is None:
        return None
    try:
        feed = json.loads(body.decode("utf-8"))
    except (UnicodeDecodeError, ValueError):
        return None
    if not isinstance(feed, dict) or not isinstance(feed.get("markets"), list):
        return None
    change = feed.get("next_change_id")
    if isinstance(change, bool) or not isinstance(change, int):
        return None
    if not all(isinstance(market, dict) for market in feed["markets"]):
        return None
    return feed


def reading(hour: int, status: int | None, body: bytes | None) -> str:
    """The one word for an answer; `status` is None when no HTTP answer came.

    `sticky` needs the feed's own "not ready" JSON for the id asked, and
    `replaced` at least one market; everything else establishes nothing.
    """
    feed = parse_feed(body)
    if status is None or feed is None:
        return NOT_ESTABLISHED
    if status == 200 and feed["markets"]:
        return REPLACED
    if status == 404 and feed == {"next_change_id": hour, "markets": []}:
        return STICKY
    return NOT_ESTABLISHED


def shown_headers(headers: list[tuple[str, str]]) -> list[tuple[str, str]]:
    """The headers that bear on caching and size, in `SHOWN_HEADERS` order, then any rate-limit header."""
    lower = [(name.lower(), name, value) for name, value in headers]
    shown = [(name, value) for want in SHOWN_HEADERS for key, name, value in lower if key == want]
    shown += [(name, value) for key, name, value in lower if key.startswith(SHOWN_PREFIXES)]
    return shown


# --------------------------------------------------------------------------
# Probe

def _utc_now() -> _dt.datetime:
    return _dt.datetime.now(_dt.timezone.utc)


def probe(hour: int, sender=None, now=None, save: Path | None = None, out=None) -> str:
    """One GET for `hour`; prints what came back and returns the one-word reading.

    Raises `ToolError` before any request for an id or a save folder it
    refuses, and after the request when no HTTP answer came.
    """
    out = out or sys.stdout
    now = now or _utc_now
    check_hour(hour, now())
    if save is not None:
        tree = git_tree_of(Path(save))
        if tree is not None:
            raise ToolError("refusing to save the body in %s: it is inside the git checkout %s. The feed's "
                            "answers stay outside every repository; pass a folder elsewhere. Nothing was sent."
                            % (save, tree))
    url = feed_url(hour)
    asked = now()
    print("request: GET %s" % url, file=out)
    print("asked: %s UTC" % asked.astimezone(_dt.timezone.utc).strftime("%Y-%m-%d %H:%M:%S"), file=out)
    try:
        status, headers, wire = (sender or https_sender)(url, request_headers())
    except OSError as err:
        print("status: no HTTP answer", file=out)
        print("probe: %s" % NOT_ESTABLISHED, file=out)
        raise ToolError("no HTTP answer came from %s (%s). This once, and only this once, the request may be "
                        "sent again; a second failure is `%s`." % (FEED_HOST, err, NOT_ESTABLISHED))
    print("status: %s" % status, file=out)
    for name, value in shown_headers(headers):
        print("header: %s: %s" % (name, value), file=out)
    print("body on the wire: %d bytes" % len(wire), file=out)
    try:
        body = decode_body(headers, wire)
    except ToolError as err:
        body = None
        print("body: unreadable (%s)" % err, file=out)
    feed = parse_feed(body)
    if body is not None:
        print("body decompressed: %d bytes" % len(body), file=out)
    if feed is None:
        print("body is not the feed's JSON", file=out)
    else:
        leagues = {market.get("league") for market in feed["markets"] if isinstance(market.get("league"), str)}
        print("next_change_id: %d" % feed["next_change_id"], file=out)
        print("markets: %d" % len(feed["markets"]), file=out)
        print("leagues: %d" % len(leagues), file=out)
    if save is not None and body is not None:
        folder = Path(save)
        folder.mkdir(parents=True, exist_ok=True)
        path = folder / ("cx-%d.json" % hour)
        path.write_bytes(body)
        print("saved the body to %s" % path, file=out)
    word = reading(hour, status, body)
    print("probe: %s" % word, file=out)
    return word


# --------------------------------------------------------------------------
# Command line

def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="py -3 -m tools.crafting_helper.price_feed",
        description="Developer-only: one request to GGG's Currency Exchange feed, to learn whether its "
                    "\"not ready\" answer for an hour stays cached once the hour has ended.")
    sub = parser.add_subparsers(dest="command", required=True, metavar="{probe}")
    p = sub.add_parser("probe", help="one GET for one ended hour; prints the status, the caching headers, the "
                                     "counts and one word")
    p.add_argument("id", help="the unix time the hour starts at, a multiple of 3600")
    p.add_argument("--save", type=Path, default=None,
                   help="keep the decompressed body in this folder, which must be outside any git checkout "
                        "(default: the body is not kept)")
    return parser


def main(argv: list[str] | None = None, sender=None, now=None) -> int:
    args = build_parser().parse_args(argv)
    try:
        probe(parse_hour(args.id), sender=sender, now=now, save=args.save)
    except (ToolError, OSError, ValueError) as err:
        print("price_feed: error: %s" % err, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
