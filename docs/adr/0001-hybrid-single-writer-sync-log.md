---
status: accepted
date: 2026-12-08
---

# Sincronització híbrida Master–Slave per microapp/àmbit via Sync Log al runtime

El clúster domèstic de Bitxu és el repositori sobirà del 100% de les dades de la persona, mentre que `*.is.bitxu.com` (basat en el runtime Rust + PostgreSQL de `../patron`) actua com una superfície selectiva d'alta disponibilitat per a les microapps i àmbits que cal tenir operatius fora de casa fins i tot amb connexió domèstica intermitent. Per evitar conflictes sense renunciar a la sobirania, adoptem un model **Single-Writer Master–Slave dinàmic per microapp o àmbit** combinat amb un **Sync Log ordenat dins PostgreSQL** gestionat pel runtime de Rust sobre un únic túnel xifrat sortint des de casa cap al cloud.

Cada microapp o àmbit opera en un dels tres **Modes de Residència** (`🏠 Només Local`, `🚇 Via Túnel` o `☁️ Alta Disponibilitat`), complementats transversalment per un **Backup Zero-Knowledge** (`🔐`) xifrat en origen abans d'abandonar la xarxa domèstica.

## Considered Options

- **Multi-Master bidireccional (CRDT / Last-Write-Wins)**: descartat perquè introdueix conflictes d'escriptura concurrent, risc de divergència d'esquemes DDL generats per agents i execució duplicada d'automatitzacions al `rules-engine`.
- **Master global únic al Cloud per a tot el sistema**: descartat perquè obligaria a pujar entitats estrictament privades a `*.is.bitxu.com` i bloquejaria les escriptures locals quan casa perd connexió a internet.
- **PostgreSQL Physical Streaming Replication (WAL binari)**: descartat perquè bloqueja tot el servidor PostgreSQL domèstic en mode només lectura i impedeix coexistir microapps amb Master a casa i rèpliques rebudes del cloud.
- **PostgreSQL Native Logical Replication (`PUBLICATION` / `SUBSCRIPTION`)**: descartat tot i suportar filtratge per esquema (`mapp_<slug>`) i per fila (`ambit_id`), perquè no replica automàticament canvis dinàmics d'esquema (`ALTER TABLE`), pot omplir el disc del cloud per *WAL slot bloat* si casa passa dies desconnectada i complica el traspàs de Master i el tunelatge del port `5432`.

## Consequences

- **Zero conflictes, zero divergència d'esquemes i zero workflows duplicats**: només el **Mestre d'Entitat** actiu accepta escriptures, publica canvis d'esquema (`draft` → `published`) i dispara el `rules-engine` i els connectors externs (SMTP, Telegram, WhatsApp).
- **DDL, dades i traspassos atòmics**: com que totes les mutacions del runtime `patron` passen per Rust, un únic `sync_log` seqüencial (`sync_seq`) transmet operacions d'esquema, dades i traspassos de titularitat sobre el túnel sortint HTTPS/WebSocket; si casa cau durant dies, reprèn des de l'últim `sync_seq` sense risc de *WAL bloat*.
- **Traspàs de Mestre (*Handover*) i *Failover* sobirà**: promoure un àmbit a `☁️ Alta Disponibilitat` o tornar-lo a `🏠`/`🚇` pausa escriptures breument, drena els registres pendents del `sync_log` i, en despublicar al cloud, executa un `purge` físic de la projecció a `*.is.bitxu.com`; davant la pèrdua definitiva del cloud, el Slave domèstic es promou manualment a Master conservant el 100% de les dades.
- **Comportament en caiguda d'internet a casa**: les microapps i àmbits `🏠` i `🚇` segueixen operant al 100% en local; les `☁️` continuen plenament operatives al cloud i resten en mode només lectura al clúster de casa fins a recuperar el túnel.
- **Relacions creuades (`FieldType::Relation`)**: mitjançant `catalog-graph`, una entitat amb Master al cloud només pot referenciar altres entitats al cloud o *stubs* mínims (`id` + etiqueta) validats; al servidor de casa, en conviure tots els Masters locals i tots els Slaves del cloud, el Perfil Unificat 360° funciona de manera completa.
- **Backup xifrat desacoblat del runtime cloud**: el **Backup Zero-Knowledge** empaqueta i xifra *client-side* les instantànies completes abans de pujar blocs opacs a object storage, de manera que el cloud no pot llegir ni les dades `🏠`/`🚇` ni el contingut històric protegit.
