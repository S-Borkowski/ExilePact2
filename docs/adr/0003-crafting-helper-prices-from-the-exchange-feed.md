# 0003: Crafting Helper prices and league names come only from GGG's public exchange feed

## Status

Accepted, 2026-12-18. Ships with Crafting Helper 1.0.1.

## Context

The owner asked for each step's and each route's cost beside its chance. A
cost needs a price for every currency, omen, bone and essence a route uses,
and those prices move hour by hour, so they have to come from somewhere
outside the app. Until 1.0.1 the app sent one request of its own: the trade
site's league list, on the player's click.

What GGG's developer docs say, read on 2026-12-17
([`price-feed-research.md`](../crafting-helper/price-feed-research.md),
§ "The endpoint", `documented`): GGG supports only the resources its API
reference lists, and working out other website endpoints is against its
terms. The trade site's exchange search and its league list are not in the
reference. The Currency Exchange feed (`web.poecdn.com`) is, and can be read
publicly, with no account and no OAuth client. Each answer is one ended hour
of exchange trades, in every league at once; the running hour cannot be had.

The guide promises that the app sends nothing unless asked. Chance needs no
network; cost does.

## Options

1. **The trade site's exchange search.** Live prices per item, but it is not
   in GGG's reference, so calling it is working out an endpoint GGG says not
   to.
2. **Prices the player types for each currency.** No request at all, but a
   route uses many items, each to be typed and kept current by hand; the
   owner chose against it.
3. **An OAuth client of GGG's API.** A confidential client needs a server
   and a secret, which an installed program cannot hold, and the feed needs
   no client at all.
4. **GGG's public Currency Exchange feed, asking for the last ended hour.**
   The freshest prices the feed has, but whether every CDN edge serves an
   hour's answer minutes after it ends, rather than a "not ready" answer
   cached while it ran, is `not established`, and a wrong answer there can
   stay cached for other players
   ([`price-feed-research.md`](../crafting-helper/price-feed-research.md),
   § "The hour the app asks for").
5. **The same feed, asking for the hour before the last ended one.** Prices
   one to two hours old, asked for an hour that has been over for at least
   an hour.

## Decision

Option 5:

- **Prices and league names come only from GGG's documented public Currency
  Exchange feed (`web.poecdn.com`).** The app drops the trade site's league
  list. The league refresh stays the player's own click and reads the feed's
  league names only, never prices.
- **One hour per open, and only with *Show average cost* on.** The switch is
  off by default; with it off the app sends no price request and shows no
  cost, and the league refresh's click is the only thing that contacts the
  feed. With it on, the app asks for one hour each time it opens. There is
  no retry, no polling and no cache of prices between runs; after a failure
  the app works as before and says why.
- **The hour asked is the one before the last ended one**, a default the
  owner may still change: the margin is one constant in `ch-app` and one in
  `ep-net` (`EXCHANGE_SETTLE`), which refuses an hour that has not been over
  that long.
- **The price of an item is our rule, labelled as ours**: the hour's traded
  volumes against the Exalted, Chaos and Divine Orb pooled by volume
  ([`crafting-cost-spec.md`](../models/crafting-cost-spec.md)). The base's
  price is the one value the player types.

## Consequences

- Every price the player sees is one to two hours old and names the league
  and the hour it is from; a league with no trades in that hour gives no
  prices and says so.
- The guide's promise holds: with the switch off the app makes no price
  request, and chance, which needs no network, has no switch.
- Whether an hour asked ten minutes after its end answers on every edge
  stays `not established`; closing it needs feed requests of their own,
  and only then could option 4 replace this one, by a new entry.
- A computer clock more than an hour fast asks for an hour still running and
  gets no prices; the app cannot see a wrong clock without a second request,
  which it never sends. The guide's Known limitations says so.
- A request that fails, or an answer the app cannot read, gives no prices
  and the reason; the app never falls back to another source.
