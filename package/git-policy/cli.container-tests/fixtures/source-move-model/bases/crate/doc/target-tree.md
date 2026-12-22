# Target tree of the fixture

```text
package/fixture/src/
  target_folder/
    mod.rs  (index: top doc lists the files below in this order, then one mod line each)
    (new folder of this round: The fixture target folder's job sentence.)
    uses/ -> native/source_folder, native/target_one
    alpha.rs  <- src/native/source_folder/alpha.rs
      The alpha module of the fixture.
    beta.rs  <- src/native/source_folder/beta.rs
      The beta module of the fixture.
    no_sentence.rs  <- src/native/source_folder/no_sentence.rs
  a/b/
    mod.rs  (index: nested header name)
    c.rs  <- src/native/a/b/c.rs
      The nested module.
  broken/
    not a row
    (new folder of this round: no close
```
