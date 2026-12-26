# 研究対象一覧

## 研究課題・評価計画台帳

- [COSM-Lang-Research-Agenda-v2.md](./COSM-Lang-Research-Agenda-v2.md)（RS-01〜RS-14、Draft・現行最新）
- [COSM-Lang-Research-Agenda-v1.md](./COSM-Lang-Research-Agenda-v1.md)（RS-01〜RS-10、Draft・保全）

## 言語研究対象

| 項目 | 基本設計 | 詳細設計 | 研究 | 実装 |
|---|---|---|---|---|
| WORD | — | — | — | — |
| ATTRIBUTE | — | — | — | — |
| 任意長・任意階層 | — | — | — | — |
| エスケープシーケンス | — | — | — | — |
| 不変カーネル | — | — | — | — |
| 可変意味空間 | — | — | — | — |
| 名前空間 | — | — | — | — |
| 辞書世代 | — | — | 基礎検証済み | — |
| 意味変遷 | — | — | — | — |
| 新語生成 | — | — | — | — |
| 語彙の代謝と復活 | — | — | — | — |
| 自由会話 | — | — | 未成立 | — |
| 仮説生成 | — | — | — | — |
| 言語の自律的進化 | — | — | 未成立 | — |

- 辞書世代: semantic definition binding / Manifest v2 で基礎検証済み。
- 自由会話・自律的進化・UPDATE 0/9 モデル境界は未成立。

## 物理表現研究資産

言語仕様として先行確定しない。

- ASCII
- Pixel
- u23
- Zstd
- QOI

証跡:

- `docs/eval/THP-TCP-Pixel-Lossless-Compression-Hypothesis-20261210.md`
- `experiments/local-llm-photon-20261210/verification/`

## 生成物

`docs/sessions/` は `tests/interop/session_*.json` 由来の生成物であり、会話原本ではない。
