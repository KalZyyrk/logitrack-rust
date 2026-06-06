# 🦀 LogiTrack Hub (Rust Engine)

LogiTrack Hub est la version haute performance et à sécurité mémoire garantie de notre stack logistique multi-protocole. Entièrement asynchrone, ce moteur s'appuie sur le runtime **Tokio** et le framework **Axum** pour centraliser et distribuer les coordonnées des chauffeurs à travers 8 canaux réseau distincts, sans aucun compromis sur la concurrence.

---

## 🗺️ Cartographie des Protocoles (Rust Ecosystem)

L'état applicatif est partagé de manière atomique et sécurisé contre les *Data Races* via un pointeur intelligent `Arc<Mutex<HubState>>` à travers les briques techniques suivantes :

| Protocole | Composant / Bibliothèque | Point d'entrée | Format |
| :--- | :--- | :--- | :--- |
| **REST API** | `axum` | `http://localhost:3000/api/v1` | JSON |
| **WebSockets** | `axum::extract::ws` + `tokio::sync::broadcast` | `ws://localhost:3000/ws` | JSON (Frames) |
| **Webhooks** | `reqwest` + `tokio::spawn` | Sortant (`X-LogiTrack-Signature`) | JSON + HMAC-SHA256 (`sha2`) |
| **gRPC** | `tonic` (généré via `build.rs`) | `127.0.0.1:50051` | Protobuf (Binaire) |
| **Message Queue** | `redis` (Tokio Multiplexed) | Connexion Redis (`:6379`) | JSON (Jobs asynchrones) |
| **SOAP (WSDL)** | `quick-xml` + `serde` | `http://localhost:3000/soap` | XML (Zero-copy parsing) |

---

## 🚀 Démarrage Rapide

### Prérequis
* **Rust & Cargo** installés (Édition 2021)
* Un serveur **Redis** local actif sur le port `6379` (requis pour la file d'attente)

### Installation & Lancement
```bash
# 1. Compiler et lancer le hub global (REST, WebSockets, gRPC, MQ Worker, SOAP)
cargo run

# 2. Générer la documentation HTML locale auto-hébergée de tout le projet
cargo doc --open
```
### Exécution de la suite de tests
La suite utilise le runtime Tokio pour lancer des instances réseau isolées sur des ports éphémères dynamiques.
```bash
cargo test -- --nocapture
```
## 🛠️ Outils de Test CLI Utiles
### 📡 Inspecter le gRPC via Evans
```bash
evans --host 127.0.0.1 --port 50051 -r repl
```
### 🔌 Écouter le flux WebSocket via Websocat
```bash
websocat ws://localhost:3000/ws
```

---

## 🗺️ 2. Roadmap LogiTrack Rust — Objectif V1 Production

Pour passer de cette V0 fonctionnelle à une architecture d'infrastructure système capable d'encaisser une charge extrême, voici les chantiers de la version 1 :

### 🏗️ Étape 1 : Optimisation fine de la Concurrence
* **Remplacement du Mutex Global (`RwLock` ou DashMap) :** Actuellement, notre `Mutex` Tokio bloque l'intégralité de la HashMap lors d'une écriture. Passer sur un `tokio::sync::RwLock` (permettant des lectures parallèles infinies) ou intégrer **`DashMap`** (une HashMap concurrente "sharded" à verrous locaux par clé) pour que la mise à jour du chauffeur A ne bloque jamais la lecture du chauffeur B.
* **Persistance Asynchrone avec SQLx :** Intégrer la crate `sqlx` en mode PostgreSQL pur et asynchrone pour lier notre State à une vraie base de données SQL compilée et vérifiée au build.

### 🔐 Étape 2 : Durcissement Sécurité & Réseau
* **gRPC sur TLS de pointe :** Configurer `tonic::transport::Server::tls_config` en utilisant la bibliothèque de cryptographie moderne et ultra-sécurisée `rustls` pour forcer le chiffrement de bout en bout.
* **Middlewares Axum & Tour (Tower-HTTP) :** Ajouter les couches de sécurité standards de l'écosystème Rust via les traits `tower` : injection de CORS fins, compression Gzip automatique des payloads de l'API REST, et Rate Limiting par IP.

### 📈 Étape 3 : Gestion du Cycle de Vie des Tâches & Observabilité
* **Gestion des Signaux de Fin (`Graceful Shutdown`) :** Utiliser `tokio::signal::ctrl_c` pour intercepter les arrêts du conteneur. Forcer le serveur gRPC Tonic et le routeur Axum à terminer les requêtes réseau en cours avant d'éteindre le processus.
* **Traçage Distribué avec `tracing` :** Remplacer les `println!` par la crate de référence `tracing`. Connecter l'application à OpenTelemetry pour générer des traces asynchrones ultra-détaillées et les exporter vers Jaeger ou Datadog.