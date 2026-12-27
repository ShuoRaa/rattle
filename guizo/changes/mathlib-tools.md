### Fixed

- The check of Mathlib no longer passes some false theorems: a project could take a name of Mathlib, or write tables that the translator trusted, and a theorem over Sort u was not asked for in Prop. By Onyx Box (OnyxBoxApp/rattle). The translator and its Lean tests have not been built or run in Guizo.
