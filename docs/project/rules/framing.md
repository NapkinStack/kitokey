# Rules of this project — framing

> Read with the framing playbook. These rules add to what every project shares, or tighten it; they never repeat it.

| # | Rule | Why | Checked by |
|---|---|---|---|
| 1 | The signed list of models (`modules/shell/registry/models.json`) is read against the market at each framing and before each release: for each of the three steps — transcription, voices, minutes —, the models offered are compared with the newer ones in published benchmarks, in French and in English, each with its source and date; each one's service or publisher still offers it, and no defect of quality is newly reported. The project runs no benchmark of quality, and a new model enters when the engine shipped runs it; the voices' models alone keep the threshold measured in PDR-0011 decision 2 (#129). What is found becomes a change of the signed list alone (D241), a deliverable when it needs a new engine, or one line saying that nothing changed. Which computers count: rule 4 of [`always.md`](./always.md). | Models are replaced within months, and an online one can stop on a date its service sets (#1802). Decided by the decider, 2026-12-22: the models offered are of the latest generation; 2026-12-23: their quality is read in published benchmarks. | Nobody yet: the framing's pull request says it was done; before a release, the coordinator does. |
