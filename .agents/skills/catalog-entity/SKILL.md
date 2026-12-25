---
name: catalog-entity
description: boykush の Backstage catalog に載せる entity と TechDocs を書くときに使う。repo の `catalog-info.yaml` を足す・直す、tag や edge（`dependsOn` / `consumesApis`）を決める、MCP サーバーの API や AiResource を書く、kind を増やす、TechDocs に何を書くか決めるときに読む。
---

# catalog の entity と TechDocs を書く

boykush の catalog は、repo をまたいで作用する関係（coding agent に届く文脈・全 repo に配る設定・remote の基盤）を持つ。**entity と関係は人が見る図であると同時に、セッションが引く索引**（`catalog-mcp`）——書き方の雑さがそのままエージェントの判断に乗る。

関わる場所:

- app の build（どの plugin を入れるか）は [boykush/backstage-app](https://github.com/boykush/backstage-app)
- 画面の設定（Home のリンク集・Catalog Graph）と kind の許可（`catalog.rules`）は [boykush/infrastructure-as-code](https://github.com/boykush/infrastructure-as-code) の `applications/backstage/app-config.yaml`
- どの repo にも属さない entity は [boykush/github-management](https://github.com/boykush/github-management) の `catalog/`。そこに置くものの決まりは、その repo の AGENTS.md が持つ

## entity の置き場

- **repo ごとの entity は、その repo の root の `catalog-info.yaml` が持つ**。Backstage が GitHub Discovery（repo-reader App で全 repo を読む）で default branch から拾う。どの repo にも属さないもの——User・repo をまたぐ System・GitHub App の台帳・共有の Resource——だけが github-management の `catalog/` に居る。中身が1つの repo の entity だけの System は、その repo が持つ。同じ entity を両方に書くと衝突する。
- **private repo の entity は、その private repo の `catalog-info.yaml` に置く**。Discovery は private repo も読み、catalog の入口はどれも呼び出し元を確かめる（owner の Access ログインと ai-review の OIDC、infrastructure-as-code の `terraform/access.tf` と `applications/agentgateway/`）ので、catalog に載せてよい。書いてはいけないのは **public repo の中**——public repo の `catalog-info.yaml` や README から private repo の entity を名前で指さない。public repo との関係は private 側から張る（public の Component に依存されるなら `dependsOn` の代わりに private 側の `dependencyOf`）。github-management の `catalog/` に private repo の entity を置かないのは、ほかの repo と同じく持ち主の repo が持つから。

## metadata

- **tag は repo が何であるか（書かれている言語など）だけを表す**。boykush/adr の README の「タグ」に並ぶ語で、ai-review（boykush/workflows）が catalog から読み、tag の付いた決定のルールをその repo に届ける。
- **cluster で動くものを持つ repo には `backstage.io/kubernetes-label-selector` を書く**。実行中の姿を Kubernetes タブに出す。値は infrastructure-as-code が kustomization で workload に付ける `app.kubernetes.io/part-of` を指す。

## 関係（edge）

- **全 repo に効く関係は対象を列挙しない**。対象の範囲を description に書く（fan-out なら同じ検索条件）。列挙すると repo の増減でずれる。除外リストも書き写さず、どこで決まっているか（renovate-runner なら `autodiscoverFilter`）を指す。
- **edge（`dependsOn` / `consumesApis`）にするのは特定の repo 間の関係だけ**で、「相手が変わると自分が影響を受ける」向きに書く。
- **`consumesApis` はその API を実際に使う repo に限る**。配るだけでは consumer にしない——wiki は wiki-mcp を配るが自分の `apm.yml` では引かないので、wiki-mcp の consumer にはしない。Renovate が上げる依存（renovate-runner の更新対象）も edge にしない。数が多いうえ、すべて renovate-runner の範囲に含まれる。

## MCP サーバーの API

- **`type: mcp-server` で書き、`remotes` には公開エンドポイントだけを置く**。公開エンドポイントは consumer との契約で、持ち主はそれを配る plugin の `mcp.json`。links から辿れる。接続するときの名前もそこが持つ。tool の一覧はサーバーの `tools/list` が正なので写さない。
- **エンドポイントを動かすときは順番を守る**。その名前を workload に届ける経路は infrastructure-as-code が持つので、infrastructure-as-code で新しい経路を足す → `mcp.json` と `remotes` を替えて consumer に届ける → 古い経路を消す、の順に進める。`mcp.json` を先に替えると、経路ができるまで繋がらない。

## AI 向けの plugin（AiResource）

- plugin（`type: plugin`）とそれが束ねる skill（`type: skill`）は、plugin を持つ repo の `catalog-info.yaml` に置く。
- `type: plugin` には MCP サーバーを指す field が無いので、plugin から API へは links で API の entity のページを指す——endpoint の URL は `remotes` と `mcp.json` が持つので写さない。
- skill の中身の場所は `backstage.io/source-location` が持つ（backstage の `catalog-backend-module-ai-model` の README）。自動で付く値は `catalog-info.yaml` の場所なので、skill のディレクトリを手で書く。

## kind を増やす

- **先に infrastructure-as-code の app-config の `catalog.rules` に許可を入れる**。Backstage が既定で知らない kind なら、その前に backstage-app に module を足す。1 entity でも弾かれるとそのファイルの location ごと落ちる（ローカルで再現済み: 24 entity → 1）。entity を足す repo の merge と向こうの rules は別経路で反映されるので、順序を踏み外すと一時的に entity が消える。
- 同じ app-config の Catalog Graph の `selectedKinds` にも足す——rules だけ通しても図に出ない。

## TechDocs に何を書くか

**TechDocs は、その文書が扱う一番具体的な entity に付ける**（鍵なら `type: ssm-parameter` の Resource、MCP サーバーなら API）。repo 単位の Component に repo の文書をまとめて詰め込まない——catalog の絞り込み（kind・type・tag）は entity に効くので、文書が Component に固まると、絞り込みで欲しい文書に辿り着けなくなる。具体的な entity に付けておけば、絞り込みがそのまま文書の索引になる。Component の TechDocs に置くのは、その repo そのものについての文書だけ。

**文書から他所を参照するときも、Backstage から追える形で書く**——edge か、参照先の entity に付いた TechDocs へのリンクで。持ち主を動かしたとき、旧い場所を指していた側は Backstage で引く（その entity への edge と TechDocs の検索）。そこから追えない参照は取り残され、追えるなら引くのはそこまででよい。TechDocs を細かく付けるのは、この引き方も entity の粒度で効かせるため。

AI の作業が速くなるほど、人の理解が追いつかなくなる（認知負債）。TechDocs はそれを防ぐ、人の理解のための文書で、AI に向けた文書（skill・指示ファイル・コメント）とは分けて置く。書くのは次の 2 層だけ。

1. **人が行うこと**——skill にできない操作。コンソールでの発行・承認・削除、ブラウザでのログイン、人が下す判断。画面の URL、入れる名前・権限・期限、値の見つけ方まで書き、AI への受け渡し（「AI が示すコマンドに貼る」）で終える。
2. **そのために理解しておくこと**——1 を迷わず行い、AI の作業を見て判断するのに要る理解。どこに何があり何がそれを持つか（持ち主へのリンクで示し、中身は写さない）、どこまでが AI の作業か、その操作がなぜ要るか。

1 に結びつかない説明は 2 に入れない。AI が CLI で済ませられる手順は skill に、持ち主のある事実は持ち主に置く。迷ったら、その段落を消したとき人が画面の前で迷うか、AI の作業を判断できなくなるかで決める。

AI と人が同じ文書を読むこともある（skill の references など）。両方に要る内容なら 1 か所に置き、TechDocs はそのパスを指す（`docs_dir`・`techdocs-ref` は任意のパスを指せる）。共有に寄せるかはケースバイケースで、references に無理に置く必要はない。

実例は infrastructure-as-code の `parameters/**/docs/index.md`（人が GUI で行う操作だけ）と、その CLI の手順を持つ skill `rotate-credential` の「Parameter Store の鍵」。
