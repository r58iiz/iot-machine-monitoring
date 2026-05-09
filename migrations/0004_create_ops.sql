CREATE TABLE ops.edge_configs (
    id                      BIGSERIAL PRIMARY KEY,
    tenant_id               BIGINT NOT NULL,
    edge_id                 BIGINT NOT NULL UNIQUE,
    mqtt_broker_url         TEXT NOT NULL,
    backend_url             TEXT NOT NULL,
    buffer_size             INT NOT NULL,
    retry_attempts          INT NOT NULL,
    retry_backoff_ms        INT NOT NULL,
    heartbeat_interval_sec  INT,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at              TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE ops.device_configs (
    id                      BIGSERIAL PRIMARY KEY,
    tenant_id               BIGINT NOT NULL,
    device_id               BIGINT NOT NULL,
    protocol                TEXT NOT NULL,
    host                    TEXT NOT NULL,
    port                    INT,
    register_address        INT NOT NULL,
    register_type           TEXT NOT NULL,
    metric                  TEXT NOT NULL,
    aggregation             TEXT NOT NULL,
    unit                    TEXT NOT NULL,
    sampling_interval_sec   INT NOT NULL,
    reporting_interval_sec  INT NOT NULL,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at              TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT              chk_device_configs_sampling_is_positive CHECK (sampling_interval_sec > 0),
    CONSTRAINT              chk_device_configs_reporting_is_positive CHECK (reporting_interval_sec > 0)
);

CREATE TABLE ops.rules (
    id          BIGSERIAL PRIMARY KEY,
    uuid        UUID NOT NULL UNIQUE DEFAULT uuidv7(),
    tenant_id   BIGINT NOT NULL,
    rule        jsonb NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE ops.alerts (
    id          BIGSERIAL PRIMARY KEY,
    uuid        UUID NOT NULL UNIQUE DEFAULT uuidv7(),
    tenant_id   BIGINT NOT NULL,
    device_id   BIGINT NOT NULL,
    type        TEXT NOT NULL,
    severity    INTEGER NOT NULL,
    message     TEXT NOT NULL,
    timestamp   TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    resolved    BOOLEAN NOT NULL,
    CONSTRAINT  chk_alerts_non_negative_severity CHECK (severity >= 0)
);

CREATE TABLE ops.device_onboarding_pins (
    id          BIGSERIAL PRIMARY KEY,
    tenant_id   BIGINT NOT NULL,
    user_id     BIGINT NOT NULL,
    pin_code    TEXT NOT NULL,
    used_at     TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    expires_at  TIMESTAMPTZ NOT NULL,
    CONSTRAINT  chk_device_onboarding_pins_created_before_expires CHECK (created_at < expires_at),
    UNIQUE (tenant_id, user_id)
);