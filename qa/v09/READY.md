# v0.9.0 candidate CI readiness

Candidate only. The actual source is the workflow run's HEAD SHA, recorded in every evidence directory. Pin Rust baseline `f277698dc63fbe0fdcb17a89e93aacb1cb5d4aa3`, independent M2 `b9ca045fa092122ff285f8b95498a87908d5ac88`, upstream Windows `1fa709d38b43c91bc812a41a4413201d40fef061`, official spec `583fa37d7279e24d60183fed1085a0430729fefe`. The separate post-tag fix `228b05d0fe610f44b5488de4c32d2916dfbf02e0` does not change production assets or renderer.

The production Linux logic suite passed 102 tests (0 failures), and exact embedded pack loader verification succeeded. The separate official-file render test is tracked in local evidence; actual Windows production parity, resource retirement in PE, full package size, cache lifecycle, UI and paired performance are now being tested. Do not treat the prototype L2 tolerance as strict zero SHA, or CI as physical Win11. No release or auto-update trigger in this workflow.

CI follow-up: the first strict run stopped at sample 20 per shard because Windows cp1252 stdout could not encode the progress arrow. Use ASCII-safe console JSON and progress text. The renderer and strict comparison gates are unchanged; rerun all shards.
