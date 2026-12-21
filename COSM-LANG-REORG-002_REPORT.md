# COSM-LANG-REORG-002 技術報告書

## 1. 概要

| 項目 | 内容 |
|---|---|
| WORK_ID | `COSM-LANG-REORG-002` |
| STATUS | `PASS` |
| 実施日 | 2026-12-22 (JST) |

STATUS は `PASS` とする。ただし、担当ADMINからの総合基本設計書 Rev.0 Draft および総合開発ロードマップ Rev.0 Draft は未受領のため「未登録・受領待ち」として残存課題に明記する。

### 移行前後メタ表

| 項目 | 移行前 | 移行後 |
|---|---|---|
| ローカルパス | `/mnt/thpdoc/Develop/THP-TCP` | `/mnt/thpdoc/Develop/COSM-Lang` |
| GitHub URL | `https://github.com/elementary-particles-Man/THP-TCP` | `https://github.com/elementary-particles-Man/COSM-Lang` |
| local origin | SSH | `https://github.com/elementary-particles-Man/COSM-Lang.git` |
| HEAD | `1495b0a39fb2bfc7f6ae1c40fd0053c424617e9c` | `12fa47c2d13632c71af0d92b9fa60b5722e94a75`（レポートコミット前） |

旧パス `/mnt/thpdoc/Develop/THP-TCP` は `/mnt/thpdoc/Develop/COSM-Lang` への互換symlinkを維持する。

移行前HEAD `1495b0a39fb2bfc7f6ae1c40fd0053c424617e9c` は、リモート最新HEADも同一 `1495b0a` であった。

移行後HEAD（レポートコミット前）`12fa47c2d13632c71af0d92b9fa60b5722e94a75` までのコミットは以下の通り。

- `689352d`: chore(reorg): reorganize THP-TCP repository as COSM-Lang (COSM-LANG-REORG-002)
- `592129d`: chore(ci): track Cargo.lock so CI --locked checks pass
- `12fa47c`: chore(ci): install cryptography for encrypted fragment vector verification

## 2. Repository ID 維持・GitHub 改称確認

既存リポジトリをin-place改称した。実行したAPI操作は以下の通り。

```bash
gh api -X PATCH repos/elementary-particles-Man/THP-TCP -f name=COSM-Lang
```

| 項目 | 値 | 前後 |
|---|---|---|
| numeric id | `1002624548` | 不変 |
| node_id | `R_kgDOO8LWJA` | 不変 |
| visibility | `public` | 不変 |
| default_branch | `main` | 不変 |
| open_issues | `0` | — |
| releases | `0` | — |
| tags | `0` | — |
| branch protection | なし（404） | — |

## 3. ディレクトリ構成・ファイル移動一覧

### 新しいディレクトリ構成（主要部）

- `README.md`, `LICENSE`（MITNC-1.0不変）, `AGENTS.md`（追跡化）, `Cargo.toml`（`resolver = "3"`）, `Cargo.lock`（追跡化）, `.gitignore`（`.codegraph/`追加、`/Cargo.lock`解除）, `.github/workflows/ci.yml`
- `docs/{design,roadmap,architecture,integration,research}/`（索引・責務境界・対応表・研究状態一覧）
- `docs/cosm-lang/`（既存9文書保持）
- `docs/spec/`（ハッシュ拘束保持）
- `docs/eval/`, `docs/devlogs/`, `docs/sessions/`（fixture生成物として明記し追跡化）
- `dictionaries/README.md`（`docs/spec/tables/`への正本索引）
- `src/cosm_langp/`（本体crate `cosm_langp`）
- `src/thp_tcp_translator/`（互換re-export薄型crate）
- `tests/interop/`, `experiments/`, `logs/`, `Olds/`（521ファイル未変更）

### ファイル移動・名称変更一覧

- `src/thp_tcp_translator/` → `src/cosm_langp/`（`git mv`、履歴維持、crate名 `cosm_langp`）
- 新設互換crate: `src/thp_tcp_translator/{Cargo.toml,src/lib.rs,src/main.rs}`（`pub use cosm_langp::*;`）
- 既存 `docs/spec/` および `docs/spec/tables/` はハッシュ拘束保全のため移動・改名なし

## 4. 履歴保全・ハッシュ検証・依存関係確認

### 既存履歴の保全結果

- force push・rebase・squash 一切なし
- 重複コミット `e9ce2b9` と `5217d9f` はそのまま保持
- 完全バックアップ: `/mnt/thpdoc/Develop/.backups/THP-TCP-pre-COSM-Lang-20261222/`
  - `thp-tcp-full.bundle` 76M verify OK
  - `untracked-and-config.tar.gz`
  - `spec-tables-eval.sha256`

### 既存仕様・辞書のハッシュ検証結果

- `sha256sum -c spec-tables-eval.sha256`: 全件一致（完了）
- Manifest v2 SHA-256 検証: `15/15 PASS`（`ng=0`）

### 依存関係の変更有無

- 外部クレート依存・バージョン変更なし。
- `pageindex2gpt-core` rev `fdaa073947584d38d7c50b887b6fccb1252facf8` を固定維持。

## 5. 回帰試験・独立 clone 検証・GitHub Actions CI 結果

### 全回帰試験結果

- `cargo fmt --all -- --check`: PASS
- `cargo test --workspace --locked`: PASS（`cosm_langp` 20 passed, 0 failed, 0 ignored; 互換crate compile/doc-test OK）
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS
- `python3 tests/interop/verify_bootstrap_vectors.py`: `bootstrap_vectors=PASS cases=4`
- `python3 tests/interop/verify_encrypted_fragment_vectors.py`: `encrypted_fragment_vectors=PASS cases=1 fragments=14`

### 独立clone検証

`/tmp/cosm-lang-verify-*` から `https://github.com/elementary-particles-Man/COSM-Lang.git` を clone し、fmt / test / clippy / bootstrap / encrypted_fragment / Manifest v2 15/15 を検証した。すべて PASS。

### GitHub Actions CI 結果

| Run | コミット | 結果 | 内容 |
|---|---|---|---|
| `50910977391` | `689352d` | failure | `Cargo.lock` が `.gitignore` で除外されていたため `--locked` エラー → 修正済み |
| `50911103742` | `592129d` | failure | Python `cryptography` 未インストール → 修正済み |
| `50911274094` | `12fa47c` | success（33s） | 全ステップ PASS |

Run `50911274094`（`12fa47c`）の全ステップ PASS 内訳は以下の通り。

- `fmt`
- `test --locked`
- `clippy --locked -D warnings`
- `verify_bootstrap_vectors.py`
- `verify_encrypted_fragment_vectors.py`
- Manifest v2 SHA-256

## 6. push 結果・ローカル／リモート一致確認

- fast-forward push 成功（`1495b0a..689352d`, `689352d..592129d`, `592129d..12fa47c`）
- ローカル `HEAD` と `refs/heads/main` が一致

## 7. 残存課題・未実施項目

- 担当ADMINからの「COSM-Lang総合基本設計書 Rev.0 Draft」および「COSM-Lang総合開発ロードマップ Rev.0 Draft（P0〜P∞）」は未受領のため未登録。R0〜R9 との対応関係は受領後に確定する。
- COSM-Lang総合詳細設計書は未作成。
- J0/C0 outer preflight orchestrator、PIG profile 1、実PHOTON Ghost間E2E、UPDATE 0/9 モデル境界、MLA責務照合・接続設計、自由会話・自律的進化研究は未実施・別工程。
- ローカル SSH 鍵設定（`git@github.com`）は未設定のまま（HTTPS経由で認証・push成功）。
- 旧 `/mnt/thpdoc/Develop/THP-TCP` symlink は外部参照移行完了後に撤去判断。

## 8. 復元手順

1. ローカル復元: `rm /mnt/thpdoc/Develop/THP-TCP && mv /mnt/thpdoc/Develop/COSM-Lang /mnt/thpdoc/Develop/THP-TCP`
2. Git履歴確認・復元: `/mnt/thpdoc/Develop/.backups/THP-TCP-pre-COSM-Lang-20261222/thp-tcp-full.bundle` から `git clone` または `git fetch`
3. GitHubリポジトリ名戻し（必要な場合のみ）: `gh api -X PATCH repos/elementary-particles-Man/COSM-Lang -f name=THP-TCP`
