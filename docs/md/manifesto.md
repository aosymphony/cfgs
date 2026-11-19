---
kind: manifesto
area: common
---

# The Configuration Manifesto

*Every key-value has one home.*

`cfgs` is the substrate that reads every installed family's key-value catalogue, explains each key-value, checks a new value, writes it where it lives and says when it takes effect. It answers to the AO manifesto and to the substrate creed. Doing its work, we have come to value:

- **A key-value declared** over a key-value discovered
- **One set of rules** over a rule per screen
- **The effective value, explained** over the value alone
- **Checked before it is written** over corrected after it breaks

## Propositions

- **1** Every key-value lives in one place.
  - **1.1** Its family declares it: what it does, what it may be, its default, where it is stored, when it applies.
- **2** The browser and the command line apply the same rules.
  - **2.1** One library decides; neither surface can disagree with the other.
- **3** A value is checked before it is written.
  - **3.1** A value that would break a family is refused, with the reason.
- **4** Every value says where it came from.
  - **4.1** Account, family, estate: each layer is shown, and which one won.
- **5** A key-value says when it takes effect.
  - **5.1** At once, or after the restart of a named service. Never "eventually".
- **6** Who may change a key-value is decided by its permission, not by who can reach the file.

## Maxims

1. *A key-value nobody can explain is a key-value nobody dares to change.*
2. *Two places for one value make two values.*
