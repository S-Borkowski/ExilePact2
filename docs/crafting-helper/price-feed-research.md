# Crafting Helper: the price feed, research note

What is known about the one web address the Crafting Helper's cost numbers
come from, GGG's Currency Exchange feed, and how each fact is known. This is
a website's interface, not a structure of the game client, so nothing here
goes into `docs/RUNTIME_DATA_MODELS.md`. No decompiler, no game memory and no
game file was used.

Every claim carries one of three labels:

- `documented`: GGG's API reference says it. Read on 2026-12-17 at
  <https://www.pathofexile.com/developer/docs/reference#currencyexchange>
  and written here in our own words.
- `measured`: an answer the feed gave us, with the date, the UTC time and
  what asked.
- `not established`: neither read nor measured. Nothing in the app may rest
  on such a line as if it were known.

No answer of the feed is in this repository: not a body, not a header dump.
The bodies stay on the developer's machine, outside every checkout.

## The endpoint

`GET https://web.poecdn.com/api/currency-exchange/poe2/<id>`

- `documented`: the feed is part of GGG's API reference and can be read
  publicly, with no account and no OAuth client. The path takes an optional
  realm (`poe2` is Path of Exile 2's) and an optional id.
- `documented`: `<id>` is a unix time cut to the hour. An hour's answer is a
  digest of the Currency Exchange trades of that hour, in every league at
  once. With no id the feed answers for the first hour of its history, not
  for the latest one.
- `documented`: the body is JSON with two keys. `next_change_id` is a unix
  time cut to the hour. `markets` is a list holding one entry per pair of
  currencies that traded in the hour, each with `league`, `market_id` (the
  two base item ids joined by a pipe), `market_pair` (the two ids), and five
  dictionaries keyed by base item id: `volume_traded`, `lowest_stock`,
  `highest_stock`, `lowest_ratio` and `highest_ratio`.
- `documented`: when `next_change_id` equals the id that was asked for, the
  end of the stream is reached, and the reader should wait for the next hour
  boundary before asking again.
- `documented`: the data is historical only. The running hour cannot be had,
  and GGG may remove old hours later.
- `documented` (GGG's developer docs, the same reading; why the app uses
  this feed and not the trade site's exchange search): GGG supports only the
  resources its reference lists, and says that working out other website
  endpoints is against its terms. The trade site's exchange search is not in
  the reference. This feed is.

## Measurements of 2026-12-17

Three requests, each one GET, sent by hand while the feature was
researched; their headers and bodies were kept on the developer's machine
("the capture" below). The times are the answers' own `Date` headers.

| Asked (UTC) | `<id>` | The hour (UTC) | Status | Size | `Akamai-Cache-Status` |
|---|---|---|---|---|---|
| 17:43:35 | 1797519600 | 2026-12-17 15:00, ended | 200 | 177,469 bytes gzip, 3,159,039 decompressed; 3,779 markets, 9 leagues | Hit from child |
| 17:47:01 | 1797184800 | 2026-12-13 18:00, ended | 200 | 129,807 bytes gzip, 2,364,635 decompressed | Hit from child |
| 17:47:07 | 1797526800 | 2026-12-17 17:00, still running | 404 | 42 bytes, not compressed | Miss from child, Hit from parent |

- `measured` (2026-12-17 17:43 and 17:47 UTC, the capture): both ended hours
  answered HTTP 200 with `Content-Encoding: gzip`, `Vary: Accept-Encoding`
  and a `Cache-Control: max-age` of just under a year. Neither answer
  carried a rate-limit header.
- `measured` (2026-12-17 17:43 UTC, the capture): one answer holds every league.
  The 15:00 hour held 9, private leagues among them.
- `measured` (2026-12-17 17:47:07 UTC, the capture): the hour that was still
  running answered HTTP 404 with a 42-byte JSON body, the feed's "not ready"
  answer: `next_change_id` equal to the id asked and an empty `markets`
  list. It came with `Cache-Control: max-age=31535991`, nine seconds short
  of 365 days, and an `Expires` nine seconds before the request plus a year.
  The CDN's parent cache already held it (`Hit from parent`); the nine
  seconds read as the time it had been there, which is a reading of the
  headers and not a measurement. A "not ready" answer is therefore handed
  out with a year's cache lifetime like any other.
- `measured` (2026-12-17 17:43:35 UTC, the capture): the 15:00 hour's `Expires` was
  2027-12-17 16:00:05. If its lifetime is the same 365 days, it entered the
  cache at 16:00:05, five seconds after the hour ended. This is a reading of
  one header, one observation.
- `not established`: the size of an answer on the wire without gzip. Always
  ask for gzip.
- `not established`: whether the feed limits requests in a way no header
  showed.

What the three requests left open: whether the "not ready" answer for
1797526800, cached for a year at 17:46:58, would still be what the feed says
once that hour had ended.

## The probe of 2026-12-18

One request closes that question for one id at one moment.
[`tools/crafting_helper/price_feed.py`](../../tools/crafting_helper/price_feed.py)
sends exactly one GET for an hour that ended at least an hour ago (HTTPS,
the feed's host only, no redirect followed, gzip accepted, the app's own
User-Agent and nothing else about the machine) and reads the answer as one
of three words:

| Word | The answer |
|---|---|
| `replaced` | HTTP 200 with at least one market |
| `sticky` | HTTP 404 whose body is the "not ready" JSON for the id asked |
| `not-established` | anything else: another status, a body that is neither, no answer |

The command, run once:

```
py -3 -m tools.crafting_helper.price_feed probe 1797526800
```

`measured` (2026-12-18 08:11:26 UTC, `price_feed.py probe`, one request, the
first HTTP answer kept as final):

| | |
|---|---|
| Asked | 2026-12-18 08:11:26 UTC, 14 hours 11 minutes after the hour ended |
| Status | 200 |
| `Date` | Fri, 18 Dec 2026 08:11:26 GMT |
| `Cache-Control` | `max-age=31484917` |
| `Expires` | Fri, 17 Dec 2027 18:00:03 GMT |
| `Vary` | `Accept-Encoding` |
| `Akamai-Cache-Status` | Hit from child |
| `Content-Type` | `application/json` |
| `Content-Encoding` | `gzip` |
| `Transfer-Encoding` | `chunked` (no `Content-Length`) |
| Rate-limit header | none |
| Body | 180,884 bytes on the wire, 3,230,073 decompressed |
| `next_change_id` | 1797530400, the next hour |
| Markets | 3,863 |
| Leagues | 9 |

probe: replaced

The same id that answered "not ready" with a year's cache lifetime at
17:47:07 UTC on 2026-12-17 answered with the hour's markets at 08:11:26 UTC
on 2026-12-18.

### What the word does not establish

It is one observation: one request, at one CDN edge, a day after the early
request.

- `not established`: when the "not ready" answer stopped being served. The
  two measurements bound it between 17:47:07 UTC on 2026-12-17 and 08:11:26
  UTC on 2026-12-18, and no more. The new answer's `Expires` (2027-12-17
  18:00:03) would put its arrival in the cache at 18:00:03, three seconds
  after the hour ended, if its lifetime is 365 days as the 404's was. That
  is a reading of one header, not a measurement of the moment, and it says
  nothing of what an edge that already held the 404 served in between.
- `not established`: how it was replaced (purged at the hour's end, keyed
  apart from the 200, or something else), and so whether it always is.
- `not established`: whether every CDN edge, or the parent cache that held
  the 404, answers as this edge did. The early request was a parent hit seen
  from one edge; this one was a hit at one edge.
- `not established`: whether an hour asked for while it runs is replaced as
  fast when many clients ask, or in another realm.
- `not established`: how long after an hour's end its answer is first
  there. The two `Expires` readings above suggest seconds; nobody asked in
  those seconds.

A second request for this id would not close any of these: it would be a
second observation at the same edge. The app's rule below is chosen to rest
on them as little as one request per open allows; the one it still rests on
is named there, with what it costs a player if it is false.

## The hour the app asks for

The two choices were the last ended hour (asked for some minutes after it
ends) and the one before it, and the probe was meant to decide between
them. It did not: `replaced` was asked 14 hours 11 minutes after the hour
ended, when either choice would have had its 200, so it cannot tell "the
last hour, ten minutes after its end" from "the hour before it". What would
decide for the last hour is whether, minutes after an hour ends, every edge
already serves its 200 and not a "not ready" answer cached while it ran, and
that is `not established` (the list above). No measurement decided the
hour. The app therefore takes the rule this work fixed in advance for an
answer that does not decide, the hour before the last ended one, and the
rule is our judgement, not a measured result.

Our rule:

- The app asks for the hour before the last ended one: the latest hour
  that ended at least one hour ago, so the hour asked for is between one
  and two hours past its end. This is the same margin
  [`price_feed.py`](../../tools/crafting_helper/price_feed.py) keeps
  (`SETTLE_SECONDS`, one hour) before it will send a request. What backs
  it: `measured` (2026-12-17 17:43:35 UTC, the capture), an hour asked 1
  hour 43 minutes after its end answered 200 with its markets; `measured`
  (2026-12-18 08:11:26 UTC, `price_feed.py probe`), an hour that had
  answered "not ready" while it ran answered 200 14 hours after its end.
  An age between one hour and 1 hour 43 minutes was not asked: that it
  answers is a reading of the two `Expires` headers (first served seconds
  after the hour ended), with about an hour to spare, not a measurement.
  The margin is our judgement, not a figure from GGG.
- `not established`, and not relied on: whether an hour asked for 10
  minutes after its end would answer 200. Nobody asked; a "not ready"
  answer there would reach the player as no costs, and could be cached for
  others with a year's lifetime.
- `not established`, and relied on: that an edge which already holds an
  hour's "not ready" answer, cached while the hour ran by anyone who asked
  early, serves the hour's 200 once the hour has been over for an hour.
  The only measurement of an hour that had answered "not ready" is the
  probe, at 14 hours 11 minutes; no edge that held the 404 was asked one to
  two hours after the end. If it is false, a player who opens the app then
  gets the 404, sees it as the reason there are no costs, and nothing asks
  again until the next open. With the PC's clock right, that app did not
  ask while the hour ran, so it did not put the 404 there. What would
  close it: for one hour, one request while it runs (whose "not ready"
  answer the parent cache already held in the capture), then one request
  for the same id an hour after its end and one two hours after, from the
  same machine. That is three requests, more than this work's one, and
  none was made.
- The hour comes from the PC's UTC clock. The shared network crate,
  `ep-net`, refuses unsent an hour that has not been over for
  `EXCHANGE_SETTLE` (one hour, the app's and `price_feed.py`'s margin) by
  its own reading of the clock, so the app never asks for a running hour,
  or one over for less than an hour, on purpose. `documented` backs that
  the running hour cannot be had; the hour's margin is our judgement, as
  above.
- A clock that gives an hour before 1797184800 (2026-12-13 18:00 UTC) asks
  nothing. That is the earliest hour this project measured to answer (the
  table above): our floor, not GGG's start of history.
- The hour and the league are shown beside the costs, so a reader can see
  which prices they are.
- One request per open, never a retry: a 404, a 429 or any other failure is
  shown as the reason there are no costs.

What stays true whichever word the probe gave: a PC clock that runs fast
moves the hour asked for closer to now. Up to an hour fast, the app asks
for an hour that has ended but by less than an hour, which no measurement
here covers; more than an hour fast, it asks for one that has not ended,
which `ep-net`, reading the same fast clock, does not refuse. Such a "not
ready" answer is cached for a year by its headers, and this note measured
once, for one id, that it did not outlast the hour by a day. That it never
outlasts the hour is `not established`.
