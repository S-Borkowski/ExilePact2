# Spawn weights: poe2db beside Craft of Exile 2

Written by `py -3 -m tools.crafting_helper.coe2_weights compare` on 2026-12-18; `py -3 -m tools.crafting_helper.coe2_weights check` holds the shipped weights to the block at the end. Ids, class names and numbers only: no affix name and no modifier text. The policy is [ADR 0002](../adr/0002-crafting-helper-weight-sources.md).

## Sources

- poe2db (https://poe2db.tw/us/, one item-class page per pool): the compared data's pages were fetched 2026-12-17.
- Craft of Exile 2 (https://beta.craftofexile.com/?game=poe2): data patch 1.0.0.5.2, its data file (https://beta.craftofexile.com/json/poe2/1.0.0.5.2/data.json?v=1797547390) and English labels read 2026-12-18, once, by hand; no tool fetches the site.
- A real weight is an integer above 1. poe2db prints 1 where it has no weight (ADR 0002).

## Counts

Every ordinary tier of every pool, jewels included, is matched to the site by class, side, affix name and required level among the modifiers the site weighs for the class; where that names more than one, the value ranges decide (13 tiers were settled so). `equal` and `differ`: both sites weigh the tier. `poe2db only`: the site shows 1 or nothing. `Craft of Exile 2 only`: poe2db shows its placeholder. `neither`: no weight on either site. Desecrated tiers are counted, not compared.

| Class | Variant | equal | differ | poe2db only | Craft of Exile 2 only | neither | unmatched | ambiguous | desecrated, not compared |
|---|---|---|---|---|---|---|---|---|---|
| Gloves | str | 177 | 0 | 0 | 5 | 0 | 0 | 0 | 8 |
| Gloves | dex | 169 | 0 | 0 | 5 | 0 | 0 | 0 | 10 |
| Gloves | int | 173 | 0 | 0 | 5 | 0 | 0 | 0 | 11 |
| Gloves | str_dex | 179 | 0 | 0 | 5 | 0 | 0 | 0 | 10 |
| Gloves | str_int | 183 | 0 | 0 | 5 | 0 | 0 | 0 | 11 |
| Gloves | dex_int | 175 | 0 | 0 | 5 | 0 | 0 | 0 | 13 |
| Boots | str | 129 | 0 | 0 | 0 | 0 | 0 | 0 | 15 |
| Boots | dex | 129 | 0 | 0 | 0 | 0 | 0 | 0 | 15 |
| Boots | int | 125 | 0 | 0 | 0 | 0 | 0 | 0 | 15 |
| Boots | str_dex | 139 | 0 | 0 | 0 | 0 | 0 | 0 | 15 |
| Boots | str_int | 135 | 0 | 0 | 0 | 0 | 0 | 0 | 15 |
| Boots | dex_int | 135 | 0 | 0 | 0 | 0 | 0 | 0 | 15 |
| Helmets | str | 137 | 0 | 0 | 0 | 0 | 0 | 0 | 14 |
| Helmets | dex | 137 | 0 | 0 | 0 | 0 | 0 | 0 | 13 |
| Helmets | int | 125 | 0 | 0 | 0 | 0 | 0 | 0 | 12 |
| Helmets | str_dex | 147 | 0 | 0 | 0 | 0 | 0 | 0 | 16 |
| Helmets | str_int | 135 | 0 | 0 | 0 | 0 | 0 | 0 | 15 |
| Helmets | dex_int | 135 | 0 | 0 | 0 | 0 | 0 | 0 | 14 |
| Body Armours | str | 144 | 0 | 0 | 0 | 0 | 0 | 0 | 10 |
| Body Armours | dex | 144 | 0 | 0 | 0 | 0 | 0 | 0 | 12 |
| Body Armours | int | 138 | 0 | 0 | 3 | 0 | 0 | 0 | 11 |
| Body Armours | str_dex | 155 | 0 | 0 | 0 | 0 | 0 | 0 | 12 |
| Body Armours | str_int | 149 | 0 | 0 | 3 | 0 | 0 | 0 | 11 |
| Body Armours | dex_int | 149 | 0 | 0 | 3 | 0 | 0 | 0 | 13 |
| Body Armours | str_dex_int | 0 | 0 | 0 | 203 | 0 | 0 | 0 | 13 |
| Tower Shields | all | 0 | 0 | 0 | 123 | 0 | 0 | 0 | 17 |
| Crest Shields | all | 0 | 0 | 0 | 132 | 0 | 0 | 0 | 19 |
| Targes | all | 0 | 0 | 0 | 134 | 0 | 0 | 0 | 19 |
| Quivers | all | 95 | 0 | 0 | 2 | 0 | 0 | 0 | 8 |
| Bucklers | all | 118 | 0 | 0 | 0 | 0 | 0 | 0 | 14 |
| Foci | all | 102 | 0 | 0 | 6 | 0 | 0 | 0 | 18 |
| Wands | all | 101 | 0 | 0 | 51 | 0 | 0 | 0 | 15 |
| One Hand Maces | all | 138 | 0 | 0 | 17 | 0 | 0 | 0 | 16 |
| One Hand Swords | all | 0 | 0 | 0 | 161 | 0 | 0 | 0 | 18 |
| Daggers | all | 0 | 0 | 0 | 157 | 0 | 0 | 0 | 18 |
| Sceptres | all | 146 | 0 | 0 | 4 | 0 | 0 | 0 | 0 |
| Spears | all | 150 | 0 | 0 | 10 | 0 | 0 | 0 | 17 |
| Bows | all | 134 | 0 | 0 | 10 | 0 | 0 | 0 | 17 |
| Staves | all | 101 | 0 | 0 | 57 | 0 | 0 | 0 | 14 |
| Two Hand Maces | all | 138 | 0 | 0 | 17 | 0 | 0 | 0 | 16 |
| Two Hand Swords | all | 0 | 0 | 0 | 161 | 0 | 0 | 0 | 18 |
| Quarterstaves | all | 146 | 0 | 0 | 7 | 0 | 0 | 0 | 12 |
| Crossbows | all | 140 | 0 | 0 | 11 | 0 | 0 | 0 | 15 |
| Talismans | all | 146 | 0 | 0 | 15 | 0 | 0 | 0 | 18 |
| Traps | all | 0 | 0 | 0 | 149 | 0 | 0 | 0 | 18 |
| Belts | all | 135 | 0 | 0 | 5 | 0 | 0 | 0 | 21 |
| Amulets | all | 203 | 0 | 0 | 9 | 0 | 0 | 0 | 31 |
| Rings | all | 198 | 0 | 0 | 5 | 0 | 0 | 0 | 22 |
| Jewels | ruby | 0 | 0 | 0 | 0 | 53 | 0 | 0 | 30 |
| Jewels | emerald | 0 | 0 | 0 | 0 | 76 | 0 | 0 | 30 |
| Jewels | sapphire | 0 | 0 | 0 | 0 | 60 | 0 | 0 | 30 |
| Jewels | diamond | 0 | 0 | 0 | 0 | 158 | 0 | 0 | 30 |
| Jewels | time-lost-ruby | 0 | 0 | 0 | 0 | 56 | 0 | 0 | 12 |
| Jewels | time-lost-emerald | 0 | 0 | 0 | 0 | 78 | 0 | 0 | 12 |
| Jewels | time-lost-sapphire | 0 | 0 | 0 | 0 | 63 | 0 | 0 | 12 |
| Jewels | time-lost-diamond | 0 | 0 | 0 | 0 | 158 | 0 | 0 | 12 |
| **All** | | **5734** | **0** | **0** | **1485** | **702** | **0** | **0** | **868** |

## Discrepancies

None: no tier is weighed by both sites with different values, and every tier matched exactly one of the site's modifiers.

## One site only

A tier only one site weighs takes that site's weight. poe2db's stays in the class data; Craft of Exile 2's enters through `apps/crafting-helper/data/weight-overrides.json`, one row per tier, never over a real poe2db weight (ADR 0002). A tier neither site weighs stays unknown.

| Class | poe2db only | Craft of Exile 2 only | neither |
|---|---|---|---|
| Gloves | 0 | 30 | 0 |
| Boots | 0 | 0 | 0 |
| Helmets | 0 | 0 | 0 |
| Body Armours | 0 | 212 | 0 |
| Tower Shields | 0 | 123 | 0 |
| Crest Shields | 0 | 132 | 0 |
| Targes | 0 | 134 | 0 |
| Quivers | 0 | 2 | 0 |
| Bucklers | 0 | 0 | 0 |
| Foci | 0 | 6 | 0 |
| Wands | 0 | 51 | 0 |
| One Hand Maces | 0 | 17 | 0 |
| One Hand Swords | 0 | 161 | 0 |
| Daggers | 0 | 157 | 0 |
| Sceptres | 0 | 4 | 0 |
| Spears | 0 | 10 | 0 |
| Bows | 0 | 10 | 0 |
| Staves | 0 | 57 | 0 |
| Two Hand Maces | 0 | 17 | 0 |
| Two Hand Swords | 0 | 161 | 0 |
| Quarterstaves | 0 | 7 | 0 |
| Crossbows | 0 | 11 | 0 |
| Talismans | 0 | 15 | 0 |
| Traps | 0 | 149 | 0 |
| Belts | 0 | 5 | 0 |
| Amulets | 0 | 9 | 0 |
| Rings | 0 | 5 | 0 |
| Jewels | 0 | 0 | 702 |

The Craft of Exile 2 only set (1485 rows) equals the shipped `weight-overrides.json` by key and weight: the shipped file stays as it is, with its read date.
The compared poe2db data is the shipped class data: nothing to replace.

## How to rerun

1. Save Craft of Exile 2's data once, by hand, into a folder outside every checkout (default `%LOCALAPPDATA%\ExilePact2\crafting-helper\coe2-cache\`): four requests, at least 3 s apart, HTTP 200 only. Read the patch from the page's two `json/poe2/<patch>/` script paths.

   ```sh
   UA="ExilePact2-crafting-helper-coe2/1 (developer data snapshot, one-time, by hand; +https://github.com/S-Borkowski/ExilePact2)"
   curl -sS --compressed -A "$UA" -o robots.txt https://beta.craftofexile.com/robots.txt
   curl -sS --compressed -A "$UA" -o poe2.html "https://beta.craftofexile.com/?game=poe2"
   curl -sS --compressed -A "$UA" -o data.json "https://beta.craftofexile.com/json/poe2/<patch>/data.json"
   curl -sS --compressed -A "$UA" -o english.json "https://beta.craftofexile.com/json/poe2/<patch>/localization/english.json"
   ```

   Write `index.json` beside them: `patch`, and `files`, one record per request with `name`, `url`, `fetched` and `status`.
2. Re-read poe2db into a fresh cache and folder outside the checkout, and see what moved: `py -3 -m tools.crafting_helper.poe2db fetch --cache <fresh> --max-age 0`, `py -3 -m tools.crafting_helper.poe2db extract --cache <fresh> --out <scratch>`, `py -3 -m tools.crafting_helper.poe2db diff apps/crafting-helper/data <scratch>`.
3. `py -3 -m tools.crafting_helper.coe2_weights compare --data <the data that will ship> --research-out <outside the checkout>` rewrites this report and the research file.
4. If `pending.poe2db_refresh` is true, extract into `apps/crafting-helper/data`; if `pending.overrides_import` is true, `py -3 -m tools.crafting_helper.weight_overrides import <research file>`; then compare again against the shipped data.
5. `py -3 -m tools.crafting_helper.coe2_weights check` exits 0 when the shipped weights are the ones this report describes.

## Block

Read by `check`. Digests are sha256 over the sorted `[class, variant, mod, tier, weight]` rows, compact JSON: `coe2_only` over the Craft of Exile 2 only rows, `poe2db_real` over every real poe2db weight of an ordinary tier.

```json
{
  "poe2db_read": "2026-12-17",
  "coe2_read": "2026-12-18",
  "coe2_patch": "1.0.0.5.2",
  "coe2_url": "https://beta.craftofexile.com/?game=poe2",
  "coe2_data_url": "https://beta.craftofexile.com/json/poe2/1.0.0.5.2/data.json?v=1797547390",
  "counts": {
    "tiers": {
      "equal": 5734,
      "differ": 0,
      "poe2db-only": 0,
      "coe2-only": 1485,
      "neither": 702,
      "unmatched": 0,
      "ambiguous": 0,
      "desecrated-not-compared": 868
    },
    "poe2db_real": 5734,
    "coe2_only_rows": 1485,
    "settled_by_ranges": 13
  },
  "digests": {
    "coe2_only": "3de855d4a297dc2fde51a39768fc065ef56c1fac4867e08ff144c6e235e360d1",
    "poe2db_real": "491a563b8a55a48933d629728422635a22f873e7533cb994380aa97383065b21"
  },
  "pending": {
    "poe2db_refresh": false,
    "overrides_import": false
  }
}
```
