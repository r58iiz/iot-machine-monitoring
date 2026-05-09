# iot-machine-monitoring

A distributed IoT system for real-time industrial machine monitoring using edge devices, MQTT-based data pipelines, and a cloud backend for telemetry storage, analytics, alerting, and predictive maintenance.

## Setup

### TL;DR

```bash
openssl genrsa -out ca.key 2048
openssl req -new -x509 -days 1826 -key ca.key -out ca.crt -config ca.cnf

openssl genrsa -out broker.key 2048
openssl req -new -key broker.key -out broker.csr -config broker.cnf
openssl x509 -req -in broker.csr -CA ca.crt -CAkey ca.key -CAcreateserial -out broker.crt -days 360 -sha256 -extensions req_ext -extfile broker.cnf

openssl genrsa -out backend.key 2048
openssl req -new -key backend.key -out backend.csr -config backend.cnf
openssl x509 -req -in backend.csr -CA ca.crt -CAkey ca.key -CAcreateserial -out backend.crt -days 360 -sha256 -extensions req_ext -extfile backend.cnf
```

### CA Certs

1. Generate a key pair for the CA; it may be password protected (`-des3`):

    ```bash
    ❯ openssl genrsa -out ca.key 2048
    ```

2. Generate a certificate for the CA signed with key created in (1):

    ```bash
    ❯ openssl req -new -x509 -days 1826 -key ca.key -out ca.crt -config ca.cnf
    ```

### Broker Certs

1. Generate a broker key pair:

    ```bash
    ❯ openssl genrsa -out broker.key 2048
    ```

2. Generate a CSR for the broker:

    ```bash
    ❯ openssl req -new -key broker.key -out broker.csr -config broker.cnf
    ```

3. Use CA key to sign the broker CSR:

    ```bash
    ❯ openssl x509 -req -in broker.csr -CA ca.crt -CAkey ca.key -CAcreateserial -out broker.crt -days 360 -sha256 -extensions req_ext -extfile broker.cnf
    ```

### Backend Certs

1. Generate a backend key pair:

    ```bash
    ❯ openssl genrsa -out backend.key 2048
    ```

2. Generate CSR:

    ```bash
    ❯ openssl req -new -key backend.key -out backend.csr -config backend.cnf
    ```

3. Use CA key to sign the broker CSR:

    ```bash
    ❯ openssl x509 -req -in backend.csr -CA ca.crt -CAkey ca.key -CAcreateserial -out backend.crt -days 360 -sha256 -extensions req_ext -extfile backend.cnf
    ```

### Edge Certs

1. Edge takes care of this during onboarding.

## Dev

### SQLx

- Quick command (drop + recreate + run migrations):

    ```powershell
    & { $env:DATABASE_URL="postgres://postgres:postgres@localhost:5432/db" ; sqlx database reset -y }
    ```

- SQLx reads `DATABASE_URL` from:
  1. From the `$env`
  2. From the `.env` in current working directory
  3. Passed as `-D/--database-url <DATABASE_URL>` to the command

- To prevent env pollution for (1), use:

  ```powershell
  & { $env:DATABASE_URL="postgres://postgres:postgres@localhost:5432/db" ; sqlx ... }
  ```

- To drop database:

   ```bash
   sqlx database drop
   ```

- To create database:

   ```bash
   sqlx database create
   ```

- To add a migration:

    ```bash
    sqlx migrate add <name>
    # Or manually create a file in `./migrations/`
    ```

- To run migrations:

    ```bash
    sqlx migrate run
    ```

- To drop (for no prompt, add `-y`), re-create database and run migrations:

    ```bash
    sqlx migrate reset -y
    ```

- To save query metadata to build offline:

    ```bash
    cargo sqlx prepare --workspace
    ```

- To check if the saved query metadata is up-to-date:

    ```bash
    cargo sqlx prepare --check --workspace
    # Non-zero exit code: Out-of-date
    ```
