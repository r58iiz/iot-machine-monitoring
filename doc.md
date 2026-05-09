# IoT Platform Architecture

## Technical Design Document

*v0.1 · Internal Review Draft*

![Figure 1 — High-level system architecture](arch_overall.png)

---

# 1. System Overview

This document describes the architecture of a multi-tenant IoT platform that collects telemetry from field devices, processes and stores the data, and exposes it through a real-time dashboard.

The platform is organised into five layers:

- Field layer (simulators + edge agents)
- Message broker
- Backend services
- Data persistence
- Web frontend

---

## 1.1 Component Summary

| Component | Language / Stack | Responsibility |
|---|---|---|
| Python Simulators | Python | Emulate sensors, PLCs, and other field devices for development and testing |
| Rust/Go Edge Agent | Rust / Go | Read sensor data, normalise it, publish telemetry via MQTT, apply config, manage TLS certs |
| MQTT Broker | Mosquitto / EMQX | Pub/sub routing, message buffering, ACL enforcement, QoS management |
| Rust Backend | Rust (Axum / Actix) | Auth, device management, cert issuance, config management, data ingestion, REST API, alert engine, ML orchestration |
| React Frontend | React / TypeScript | Real-time dashboard, config editor, alert visualisation, tenant and user management |
| Time-Series DB | InfluxDB / TimescaleDB | Store and query high-frequency telemetry |
| SQL DB | PostgreSQL | Store users, tenants, configurations, and rules |
| ML Service | Python (FastAPI) | Load anomaly detection models and return prediction scores to the backend |

---

# 2. Data Flows

## 2.1 Data Plane (Telemetry)

Telemetry flows from field devices through the edge agent to the broker and on to the backend for storage and fan-out to the UI. This is a unidirectional, high-throughput path.

![Figure 2 — Telemetry data plane](data_plane.png)

### Topic format

```txt
tenant/{tenant_id}/data/{device_id}/events
```

```txt
tenant/{tenant_id}/data/{device_id}/metrics
```

| Topic                          | Publisher | Subscriber | QoS    | Example payload                           |
|--------------------------------|-----------|------------|--------|-------------------------------------------|
| `…/data/{device_id}/events`  | Edge      | Backend    | 0 or 1 | `{ "event": "machine_started" }`          |
| `…/data/{device_id}/metrics` | Edge      | Backend    | 0 or 1 | `{ "temperature": 74.2, "humidity": 42 }` |

---

## 2.2 Control Plane (Config & Commands)

Configuration and commands travel in the opposite direction — from operators via the UI through the backend and broker down to the edge agent.

Every message has a corresponding acknowledgement topic so the backend can track delivery state.

![Figure 3 — Control plane (bidirectional)](control_plane.png)

| Topic                                    | Publisher | Subscriber | QoS    |
|------------------------------------------|-----------|------------|--------|
| `…/control/edge/{edge_id}/config`      | Backend   | Edge       | 1 or 2 |
| `…/control/edge/{edge_id}/config_ack`  | Edge      | Backend    | 1      |
| `…/control/edge/{edge_id}/command`     | Backend   | Edge       | 1 or 2 |
| `…/control/edge/{edge_id}/command_ack` | Edge      | Backend    | 1      |

---

## 2.3 System Plane (Status & Logs)

The system plane carries operational metadata:

- Heartbeats
- Structured logs
- Device state changes
- Platform-generated alerts

| Topic                                 | Publisher      | Subscriber      |
|---------------------------------------|----------------|-----------------|
| `…/system/edge/{edge_id}/status`    | Edge           | Backend         |
| `…/system/edge/{edge_id}/logs`      | Edge           | Backend         |
| `…/system/device/{device_id}/state` | Edge / Backend | Backend / Edge  |
| `…/system/alerts`                   | Backend        | Edge (optional) |

---

## 2.4 MQTT Topic Namespace

![Figure 4 — Topic hierarchy (all planes)](topics.png)

---

# 3. Component Details

## 3.1 Rust/Go Edge Agent

The edge agent is the on-premise gateway between the physical world and the cloud.

- Read data from sensors, PLCs, and other field devices (serial, Modbus, OPC-UA, etc.)
- Normalise and pre-process raw readings before publishing
- Publish telemetry to the data plane topics (MQTT)
- Subscribe to control plane topics and apply received configurations
- Handle TLS certificate lifecycle: initial CSR generation and periodic renewal
- Implement local buffering and back-pressure to handle connectivity gaps

---

## 3.2 Rust Backend

The backend is the central nervous system of the platform.

It is stateless at the process level and relies on the database and broker for persistence and messaging.

- Authentication and JWT-based authorisation (role enforcement)
- Device and edge management: registration, metadata, lifecycle state
- Bootstrap and certificate issuance (CA operations via OpenSSL)
- Configuration management: store in SQL, publish to MQTT on change
- MQTT subscriber: ingest telemetry from the broker and write to the time-series DB
- REST API for the frontend and external integrations
- Alert engine: evaluate rules against incoming telemetry, fire actions
- ML orchestration: forward data to the ML service and handle returned anomaly scores

---

## 3.3 ML Service

- Expose a REST endpoint that accepts a batch of telemetry readings
- Load pre-trained anomaly detection models (scikit-learn, PyTorch, etc.)
- Return prediction scores (e.g. anomaly probability) to the backend

---

## 3.4 React Frontend

- Real-time dashboard: live WebSocket feed + historical charts from the REST API
- Device and edge management UI: register, inspect, revoke
- Config editor: structured form that posts to the backend and tracks deploy status
- Alerts visualisation: list, filter, acknowledge, and drill into triggered rules
- Tenant and user management: invite users, assign roles

---

# 4. Security

## 4.1 Mutual TLS (mTLS)

All MQTT connections use TLS on port `8883`.

The broker is configured to require a valid client certificate, and the certificate CN is used as the MQTT username — eliminating the need for separate password-based auth on the message layer.

![Figure 5 — mTLS certificate chain](tls.png)

### Mosquitto broker configuration

```conf
listener 8883
cafile   /etc/mosquitto/ca_certificates/ca.crt
certfile /etc/mosquitto/certs/server.crt
keyfile  /etc/mosquitto/certs/server.key
require_certificate true
use_identity_as_username true
```

### Client certificate CN format

```txt
edge:{tenant_id}:{edge_id}
```

### CSR validation rules (backend)

- CN must match the authenticated edge ID
- No unexpected Subject Alternative Names (prevent SAN injection)
- Minimum RSA key size: 2048 bits

---

## 4.2 Roles & Access Control

| Role | Capabilities |
|---|---|
| Admin | Full control — manage users, tenants, edges, devices, configs, and rules |
| Operator | View all data + send configs and commands (cannot manage users or tenants) |
| Viewer | Read-only — dashboards and alert history only |

---

## 4.3 User & Tenant Model

- Creating an account does not grant access to any tenant
- A user can create a new tenant, at which point they become the tenant Admin
- Admins invite other users by email address and assign them Operator or Viewer roles within that tenant

---

# 5. Edge Onboarding

Edges are claimed with a short-lived PIN generated by the backend (or an admin via the UI).

The sequence below describes the full bootstrap handshake.

![Figure 6 — Edge onboarding sequence](onboarding.png)

---

## 5.1 Onboarding Steps

1. Admin generates a one-time PIN (with expiry) via the frontend.
2. Operator enters the backend URL, PIN, and a human-readable edge name into the edge agent.
3. Edge generates an RSA key pair and a Certificate Signing Request (CSR).
4. Edge calls `POST /api/v1/edges/claim` with the PIN and CSR.
5. Backend validates the PIN, applies rate limiting, assigns a UUID to the edge, and signs the CSR.  
   `CN = edge:{tenant_id}:{edge_id}`
6. Backend returns:
   - `edge_id`
   - `tenant_id`
   - `broker_url`
   - `edge.crt`
   - `ca.crt`
7. Edge stores the credentials and connects to the MQTT broker.  
   Status transitions:
   `BOOTSTRAPPING → ACTIVE`

---

## 5.2 Edge Lifecycle States

| State         | Description                                                      |
|---------------|------------------------------------------------------------------|
| BOOTSTRAPPING | Initial connection: PIN validated, certificates being exchanged  |
| ACTIVE        | Fully operational — publishing telemetry and receiving configs |
| ERROR         | Critical failure — manual intervention required                |
| OFFLINE       | No heartbeat received within threshold                           |
| REVOKED       | Certificate revoked — edge will be refused broker connections  |

---

# 6. Configuration System

## 6.1 Config Types

- Edge config — define inputs (sensor mappings), processors (transformations), and outputs (topic routing)
- Alert rules — condition trees evaluated against incoming telemetry
- ML settings — model selection, thresholds, and feature mappings

---

## 6.2 Config Lifecycle

| Stage    | Description                                                                                |
|----------|--------------------------------------------------------------------------------------------|
| Generate | Admin or operator creates or edits the config via the UI config editor                     |
| Validate | Backend validates the config schema before persisting                                      |
| Deploy   | Backend persists the config to SQL and publishes it to the MQTT control topic (QoS 1/2)    |
| Ack      | Edge applies the config and publishes a `config_ack`. Backend marks the config as deployed |
| Rollback | Backend re-publishes the previous config version if the ack is not received within timeout |

---

# 7. Alert Rules

Alert rules are stored as JSON documents.

They support:

- Nested AND/OR logic
- Variable substitution
- Multiple action types

---

## 7.1 Rule Schema Example

```json
{
  "id": "rule_1",
  "type": "condition",
  "when": {
    "any": [
      {
        "all": [
          {
            "fact": "temperature",
            "operator": ">",
            "value": { "var": "max_temp_threshold" }
          },
          {
            "fact": "humidity",
            "operator": "<",
            "value": 30
          }
        ]
      },
      {
        "fact": "event",
        "operator": "==",
        "value": "fire_alarm"
      }
    ]
  },
  "then": [
    {
      "action": "alert",
      "params": { "channel": "email" }
    },
    {
      "action": "log",
      "params": {
        "level": "warning",
        "message": "Temp too high"
      }
    },
    {
      "action": "trigger_workflow",
      "params": {
        "id": "cooling_system"
      }
    }
  ]
}
```

---

## 7.2 Supported Operators

| Operator    | Type       | Description                                                          |
|-------------|------------|----------------------------------------------------------------------|
| `> < >= <=` | Numeric    | Greater than, less than, and their inclusive variants                |
| `== !=`     | Equality   | Strict equality and inequality (works on strings, numbers, booleans) |
| `in`        | Membership | Value exists in a provided list                                      |
| `exists`    | Presence   | Field is present in the incoming fact object                         |

---

# 8. QoS & Reliability

## 8.1 MQTT QoS Levels

| QoS | Guarantee                      | Overhead | Used for                                                   |
|-----|--------------------------------|----------|------------------------------------------------------------|
| 0   | At most once (fire and forget) | Lowest   | High-frequency metrics where occasional loss is acceptable |
| 1   | At least once                  | Medium   | Events, commands, config changes                           |
| 2   | Exactly once                   | Highest  | Critical commands where duplicates would cause issues      |

---

## 8.2 Back-pressure & Flow Control

- Edge performs local batching and rate limiting before publishing
- Broker retains messages for subscribed clients that are temporarily offline
- Backend applies configurable ingestion rate limits per tenant
- Telemetry uses QoS 0 or 1; config/command messages use QoS 1 or 2

---

## 8.3 Failure Handling

| Failure              | Mitigation                                                                           |
|----------------------|--------------------------------------------------------------------------------------|
| Broker unavailable   | Edge queues messages locally; reconnects with exponential back-off                   |
| Bad / malformed data | Backend validates schema on ingestion; bad messages are dead-lettered and logged     |
| ML service failure   | Backend logs the error, skips anomaly scoring for that batch, and raises an alert    |
| Backend unavailable  | Broker retains control-plane messages; edge continues operating on last known config |

---

# 9. Open Items & Future Work

| # | Topic                    | Notes                                                                  |
|---|--------------------------|------------------------------------------------------------------------|
| 1 | Message format spec      | Define JSON schemas for events, metrics, and control payloads          |
| 2 | Distributed tracing      | Integrate OpenTelemetry for end-to-end request tracing                 |
| 3 | Token revocation         | Implement JWT blocklist for immediate session invalidation             |
| 4 | Config rollback          | Formalise timeout + rollback policy for unacknowledged deploys         |
| 5 | REVOKED edge state       | Decide on cert revocation flow (CRL vs OCSP vs broker deny-list)       |
| 6 | Global validation system | Unified schema validation across API, MQTT payloads, and rule engine   |
| 7 | Observability metrics    | Surface ingestion rate, processing latency, and error counts to the UI |
| 8 | Device state ownership   | Clarify who publishes and subscribes to `system/device/{id}/state`     |
