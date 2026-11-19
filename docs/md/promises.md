---
kind: analysis
topic: promises
area: common
---

# Configuration — the promise ledger

Every value pair, proposition and maxim of [the cfgs manifesto](manifesto.md) is a promise; this ledger says, for each, whether the code keeps it today and which work keeps it where it does not.

| no | promise | state | evidence | the work that keeps it |
|---|---|---|---|---|
| V1 | **A key-value declared** over a key-value discovered | partly kept | `lib/src/catalogue.rs`: `Setting`, `check` (a catalogue that misses a field is named); `lib/src/discover.rs`: `installed`, `fleet`; test `installed_and_fleet_catalogues_are_found_and_a_bad_one_is_named`; 45 of the 72 `ao-*` repos ship `specs/configs/settings.yaml`, and nothing refuses a key-value a family reads without declaring it | a key-value catalogue in every family, and a fleet gate that refuses an environment variable or config field read in code but missing from the family's catalogue |
| V2 | **One set of rules** over a rule per screen | kept | the GUI daemon uses the same library: `fgui/daemon/src/settings.rs` re-exports `cfgs_lib::catalogue::{check, validate, permission_for}`; the CLI `cli/src/main.rs` imports the same functions | — |
| V3 | **The effective value, explained** over the value alone | kept | `lib/src/layers.rs`: `Resolved` (value, source, every layer, candidates, inherited); `cli/src/main.rs` prints the source and the candidates; tests `the_precedence_chain_global_caller_own`, `the_account_sits_on_top_of_the_family_layers` | — |
| V4 | **Checked before it is written** over corrected after it breaks | kept | `lib/src/catalogue.rs`: `validate` before every write (`Layers::write`, the CLI `set kv`); tests `a_bad_value_is_refused_with_what_it_may_be`, `cli/tests/cfgs.rs`: `a_bad_value_or_key_is_refused_by_name` | — |
| 1 | Every key-value lives in one place. | partly kept | each declared key-value names one store (`Setting::store`, `field`, `env`, `file`; `stores.rs` reads and writes it); undeclared key-values of the 27 repos without a catalogue live wherever their code reads them | as in V1 |
| 1.1 | Its family declares it: what it does, what it may be, its default, where it is stored, when it applies. | kept | `lib/src/catalogue.rs`: `Setting` fields `label`/`help`, `kind`/`values`/`min`/`max`, `default`, `store`/`field`/`env`/`file`, `applies`; `check` refuses a catalogue that breaks the shape; tests `the_three_shipped_catalogues_pass_the_check`, `every_sibling_catalogue_names_a_group_for_every_setting` | — |
| 2 | The browser and the command line apply the same rules. | kept | see V2; `cli/tests/cfgs.rs`: `a_gui_daemon_switch_without_a_running_daemon_says_so` (the CLI hands a daemon key-value to the daemon that checks it the same way) | — |
| 2.1 | One library decides; neither surface can disagree with the other. | kept | `lib/` (`cfgs_lib`) is the only implementation of `validate`, `permission_for` and the layer precedence `layers::resolve`; both `cli/src/main.rs` and `fgui/daemon/src/settings.rs` call it | — |
| 3 | A value is checked before it is written. | kept | see V4; `scenario set-reset` | — |
| 3.1 | A value that would break a family is refused, with the reason. | partly kept | the declared constraints are checked with a reason (`validate`: type, choices, `min`/`max`, map names; `allowed` names what it may be); a value that fits the type but breaks the family (an unreachable URL, a unit that does not exist) is not checked — there is no family check hook | a per-setting check a family declares in its catalogue (a command or rule `cfgs set` runs before writing), refusing with the family's reason |
| 4 | Every value says where it came from. | kept | `layers::Resolved::source`, `Source::word`; `cli/src/main.rs`: the value printed with its source word; scenario `help-list-get` | — |
| 4.1 | Account, family, estate: each layer is shown, and which one won. | kept | `Resolved` carries `global`, `caller`, `own`, `account`, `forced` and the winner `source`; tests `the_account_sits_on_top_of_the_family_layers`, `a_forced_global_beats_substrate_product_and_account`; scenario `force-clear` | — |
| 5 | A key-value says when it takes effect. | kept | `Setting::applies`, `Setting::applies_text`, `Setting::restarts`; test `when_a_change_counts_is_said` | — |
| 5.1 | At once, or after the restart of a named service. Never "eventually". | kept | `catalogue::check` refuses an `applies` other than `now`, `next-command` or `restart:<unit>` with a named unit | — |
| 6 | Who may change a key-value is decided by its permission, not by who can reach the file. | partly kept | `catalogue::permission_for` (by scope); `cli/src/main.rs`: the change gated on the caller's permission; tests `the_permission_follows_the_scope`, `cli/tests/cfgs.rs`: `an_estate_with_accounts_asks_for_the_permission`; every audit line in `lib/src/audit.rs`; the stores themselves stay plain files under `$AO_HOME`/`$AO_DATA` that anyone with file access changes without a check or an audit line | keep the estate's key-value files writable only by the service account and change them through `cfgs` alone; a `cfgs verify` that finds and reports out-of-band edits against the audit (`audit::verify`) |
| M1 | *A key-value nobody can explain is a key-value nobody dares to change.* | kept | every declared key-value carries `label`, `help`, `examples` and its allowed values (`aoex cfgs help`); test `help_names_every_setting_of_every_installed_family` | — |
| M2 | *Two places for one value make two values.* | partly kept | one store per declared key-value, renamed keys kept as `aliases` of the same store (test `a_former_key_finds_the_renamed_setting_and_is_checked`); undeclared key-values are not covered | as in V1 |

kept 12 · partly kept 5 · not yet kept 0
