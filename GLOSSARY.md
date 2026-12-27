# Bitxu

Ecosistema modular de sobirania digital que permet a les persones operar la seva pròpia infraestructura, dades, continguts i agents d'intel·ligència artificial entre la llar i el núvol.

## Llenguatge

### Maquinari i Clúster Sobirà

**Controlador**:
La unitat central d'un clúster domèstic que coordina els recursos compartits, la xarxa interna i l'estat de tots els serveis.
_Avoid_: Master server, servidor central, host principal

**Node Apilable**:
Una unitat de còmput i emmagatzematge addicional que s'incorpora al clúster i aporta maquinari propi i un conjunt d'aplicacions aïllades.
_Avoid_: Client, worker, esclau de maquinari, placa secundària

**Mòdul Bitxu**:
Unitat funcional versionada que declara les seves aplicacions, requisits mínims de maquinari, registre de canvis i assistent de configuració inicial.
_Avoid_: Paquet, plugin, app del node, chart

**Emparellament**:
El procés mitjançant el qual un Controlador o un Node Apilable rep credencials d'accés i s'integra de forma autoritzada dins del clúster domèstic.
_Avoid_: Onboarding, vinculació, pairing, registre lliure

**Control de Requisits**:
Verificació prèvia que impedeix instal·lar o actualitzar un Mòdul Bitxu quan el maquinari disponible no compleix els mínims declarats per aquella versió.
_Avoid_: Validació manual, filtre de paquets, comprovació d'instal·lador

**Assistent de Configuració**:
Interfície guiada que s'habilita automàticament en desplegar un Mòdul Bitxu perquè la persona el personalitzi abans del primer ús.
_Avoid_: Panell tècnic, fitxer de configuració manual, wizard d'administrador

**Instància Bitxu**:
Instal·lació sobirana completa i autònoma —sigui a la llar, en un servidor propi contractat o a la Superfície Anywhere— que disposa de la seva pròpia identitat, catàleg de serveis i resolució de noms sense dependre de cap altra instal·lació.
_Avoid_: Node únic, clúster dependent, servidor secundari

**Pack Bitxu**:
Conjunt curat de Mòduls Bitxu, perfil d'identitat i requisits globals de capacitat preparat per instal·lar un entorn complet de sobirania (Llar, Pime o Arquitectura Híbrida) en una sola acció.
_Avoid_: Llista solta de contenidors, recepta manual, paquet monolític

### Dades, Sobirania i Residència

**Microapp**:
Aplicació atòmica que gestiona una única entitat de dades pròpia, les seves extensions i les seves regles dins del sistema.
_Avoid_: Mòdul monolític, base de dades, aplicació multi-taula

**Àmbit**:
Segmentació transversal que agrupa registres i activitat a través de múltiples microapps segons un context de vida o treball.
_Avoid_: Carpeta, espai de treball, tenant secundari

**Superfície Anywhere**:
L'entorn remot de Bitxu que exposa de forma segura les dades i capacitats autoritzades fora de la xarxa domèstica tant a persones com a agents externs.
_Avoid_: Núvol total, servidor públic, repositori cloud

**Mode de Residència**:
La política assignada a una Microapp o Àmbit que determina on resideix i s'executa entre tres estats: `Només Local`, `Via Túnel` o `Alta Disponibilitat`.
_Avoid_: Estat de còpia, configuració de xarxa, mode cloud

**Mestre d'Entitat**:
L'únic entorn (llar o Superfície Anywhere) autoritzat a acceptar escriptures, canvis estructurals i execució d'automatitzacions per a una Microapp o Àmbit concret.
_Avoid_: Font primària global, multi-mestre, servidor autoritatiu únic

**Traspàs de Mestre**:
L'operació ordenada per moure la titularitat d'escriptura d'una Microapp o Àmbit entre la llar i la Superfície Anywhere sense pèrdua de dades ni conflictes.
_Avoid_: Migració manual, failover improvisat, resincronització forçada

**Backup Zero-Knowledge**:
Còpia de seguretat opaca de tot el repositori domèstic xifrada abans de sortir de la llar amb claus exclusives de la persona propietària.
_Avoid_: Rèplica al núvol, còpia compartida, sincronització pública

**Federació entre Instàncies**:
Vincle opcional i reversible establert entre dues o més Instàncies Bitxu perquè intercanviïn el Mestre d'Entitat d'una Microapp, serveixin de passarel·la xifrada o comparteixin confiança d'identitat sense perdre l'autonomia individual.
_Avoid_: Acoblament obligatori, dependència del núvol, replicació global forçada

### Intel·ligència i Desconnexió

**Passarel·la LLM**:
Punt únic d'accés simplificat on la persona propietària registra les seves claus de models externs (prioritzant polítiques de retenció zero) o models locals futurs.
_Avoid_: Router d'IA complex, proveïdor únic, motor encastat

**Infraestructura Agèntica**:
Capa base de memòria estructurada, fitxers sobirans, cerca pròpia, correu, missatgeria i activadors proactius que permet a qualsevol agent operar sobre dades sobiranes sota permisos explícits.
_Avoid_: Lògica d'agent aïllada, integracions soltes, connector sense governança

**Repositori de Fitxers Agèntic**:
Espai sobirà estructurat per Àmbit on la persona i l'Agent Sobirà intercanvien entrades, esborranys temporals i fitxers consolidats sota permisos explícits.
_Avoid_: Disc compartit genèric, carpeta del sistema, núvol d'arxius

**Aprovació Humana**:
Confirmació explícita i auditable de la persona propietària abans que l'Agent Sobirà executi una acció externa, irreversible o destructiva.
_Avoid_: Confirmació implícita, execució silenciosa, bypass automàtic

**Agent Sobirà**:
Assistent conversacional i de veu que raona a través de la Passarel·la LLM i actua exclusivament mitjançant la Infraestructura Agèntica i les seves automatitzacions.
_Avoid_: Xatbot genèric, assistent de tercers, copilot extern

**Telèfon Minimalista**:
Dispositiu personal reduït a les funcions essencials per tancar la desconnexió tecnològica: Agent Sobirà, correu, telefonia, missatgeria i continguts propis.
_Avoid_: Telèfon intel·ligent convencional, terminal de propòsit general
