---
status: accepted
date: 2026-12-08
---

# Identitat local lleugera (LLDAP + OIDC), DNS intern CoreDNS i CA privada domèstica

Per oferir gestió d'usuaris estàndard i connexions domèstiques segures sense castigar la memòria de microordinadors ARM, adoptem **LLDAP** (~15 MB RAM) combinat amb un proveïdor **OIDC** lleuger (Authelia o Pocket ID), ocults darrere d'una API/UI i un servidor MCP molt senzills al Controlador (`bitxu-ctl`). El Controlador executa **CoreDNS** per resoldre automàticament les rutes internes `*.bitxu.home` juntament amb **mDNS (`bitxu.local`)** per al descobriment sense tocar el router, tot protegit per una autoritat de certificació domèstica (`bitxu-ca`) que emet certificats TLS locals per a cada mòdul instal·lat.

## Considered Options

- **Keycloak**: el consum base de memòria (500 MB–1 GB+ en JVM) és desproporcionat per a plaques ARM domèstiques de 2–4 GB.
- **OpenLDAP pur + OAuth implementat a mà**: complexitat operativa innecessària i risc de regressió de seguretat en un entorn sense administrador dedicat.
- **Accés directe per IP i port sense DNS ni TLS intern**: degrada l'experiència d'ús a casa i bloqueja capacitats del navegador com el micròfon per a veu o PWAs que requereixen HTTPS.

## Consequences

- **Petjada mínima i compatibilitat total**: per sota de ~40 MB de RAM a ARM64, dona servei tant a aplicacions clàssiques de multimèdia/correu (via LDAP) com a aplicacions web, `patron` i clients MCP (via OIDC / OAuth 2.1).
- **Aprovisionament automàtic per mòdul**: en desplegar un `Bitxu Module`, el Controlador registra les entrades a CoreDNS, emet el certificat TLS local i crea els grups o clients OIDC declarats al manifest.
- **Federació amb `*.is.bitxu.com`**: la identitat local es vincula amb el tenant remot mitjançant tokens OAuth 2.1 d'*scopes* granulars sense obligar a mantenir contrasenyes duplicades.
- **Testabilitat local**: LLDAP, el proveïdor OIDC i CoreDNS disposen d'imatges `linux/arm64` que arrenquen en segons amb `docker compose`; les rutes es verifiquen amb `dig @127.0.0.1 -p 1053` i sota `*.bitxu.localhost` (resolució nativa a `127.0.0.1` a macOS sense editar `/etc/hosts`), comprovant en un test integrat que un usuari creat a l'API de Bitxu autentica tant per LDAP com per OIDC.
