# COSM-Lang Architecture Index

## 名称体系

| 区分 | 名称 |
|---|---|
| プロジェクト全体 | COSM-Lang |
| 言語仕様・プロトコル | COSM-LangP |
| 旧名称 | THP-TCP（別名 LSC-TCP / AI-TCP） |
| ローカルパス | `/mnt/thpdoc/Develop/COSM-Lang`（旧 `/mnt/thpdoc/Develop/THP-TCP`） |
| GitHub | `elementary-particles-Man/COSM-Lang`（旧 `THP-TCP`） |

## 旧 THP-TCP との対応

| 新配置 | 旧配置・備考 |
|---|---|
| `src/cosm_langp/` | 旧 `src/thp_tcp_translator/`（crate `cosm_langp`） |
| `src/thp_tcp_translator` | 互換用薄型 crate を維持 |
| `docs/spec/` 内の既存ファイル | ハッシュ拘束（Manifest v2）保全のため旧配置・旧ファイル名を維持 |
| `dictionaries/` | 実ファイルは `docs/spec/tables/` を正本保持し、索引のみ配置 |

## 変更方針

- wire形式を変更していない。
- Token番号を変更していない。
- 暗号契約を変更していない。
- 辞書形式を変更していない。
- 既存意味定義を変更していない。
