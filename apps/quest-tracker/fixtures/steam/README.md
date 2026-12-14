# Steam library lists

Hand-written copies of the shape of Steam's list of libraries,
`<Steam folder>\steamapps\libraryfolders.vdf`, for the log discovery tests
(`crates/qt-app/tests/discover.rs`). Every value is made up: the library
paths, labels, content ids, sizes, timestamps and app ids are placeholders,
and nothing here comes from anyone's machine.

| File | What it holds |
|---|---|
| `libraryfolders_single.vdf` | one library, `0`, the Steam folder itself: the shape measured on the owner's machine |
| `libraryfolders_multi.vdf` | that shape with a second numbered library block, `1`, on another drive: built from Valve's format, reported, not measured on a Steam install |
| `libraryfolders_malformed.vdf` | the single shape with its root block never closed: discovery must report it and carry on, never panic |

**What was measured.** On the owner's machine, 2026-12-14, with Steam
installed and no Steam copy of Path of Exile 2: the list is at
`steamapps\libraryfolders.vdf` under the Steam folder (a byte-identical copy
sits under `config\`, which discovery does not read); it is plain ASCII with
no byte-order mark, LF line endings, tab indentation and every token in
double quotes; one root key `libraryfolders` holds one block per library,
keyed by a number in quotes (`0` there, the Steam folder itself), each with
the string keys `path`, `label`, `contentid`, `totalsize`,
`update_clean_bytes_tally` and `time_last_update_verified` and a block
`apps` of app id to size; the backslashes in `path` are doubled. The key
structure was read through a `sed` that replaced every value, so no value
was copied.

**What is a static reading.** The text format: Valve's own header,
<https://raw.githubusercontent.com/ValveSoftware/source-sdk-2013/master/src/public/tier1/KeyValues.h>,
fetched 2026-12-14, its comment "About KeyValues Text File Format": the
braces and the double quote are the only control characters, a token is
quoted or bare, a brace after a key opens its sub-keys, white space is
space, CR, LF and tab, and a quoted token may hold `\n`, `\t`, `\\` and `\"`.

**What is reported, not measured on a Steam install.** That a second
library is another numbered block of the same shape (the owner's machine has
one library), which is why discovery takes every block under the root that
has a `path`, whatever its key. Comments (`//`) are not established either,
so no fixture has one.

The paths `X:\\Fixture\\Steam` and `Y:\\Fixture\\SteamLibrary` are
placeholders: a test that needs real folders writes a copy with them
replaced by folders in its temporary directory. Git may check these files
out with CRLF endings; the format counts CR as white space, so the tests
read them the same either way.
