# Raw-ground reader freeze

Base HEAD: `c3c55c615f78c4477ed8cbe9621fdb7b881ab766`.

| file | SHA-256 |
| --- | --- |
| `supplied_native_publication.rs` | `28fa21bc88dfa51482544a5e9f20dba7c3f3b7ffc518e7d025890355efee51e4` |
| `supplied_native.rs` | `dde9dfc5a3070aaf55254e343a7c0d3f60ec4b2aa75f17d2e63213c4feece711` |
| `author-two-file-source.patch` | `d0b91b97beb461a356dee476d0fbfbc58c417c85c3042b9ed9ae1482122a38e2` |

Ran: `cargo check -p openwepp-runner`; reader module (19 tests); r3 V3
publication; r7 two-phase publication; recooling Direct-to-reader publication.
The first implementation did **not** explicitly run the required paired `+0.1`
footer, scale-cancellation, internally closed detached-clock, nonzero edge plus
transport, or hourly vapor-pair mutation cases. The primary reviewer found the
raw fold incomplete; this freeze is HOLD, not acceptance.

Custody correction: the author two-file patch is retained under the distinct name above.
The parent twelve-file `source.patch` remains bound by `source.json` (SHA-256 `1dca72e660c3fd4b4ff54f1b15370ed0716fb9062664826ee1d012685c48d834`).
