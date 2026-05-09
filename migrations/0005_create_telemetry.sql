CREATE TABLE telemetry.metrics (
    time        TIMESTAMPTZ NOT NULL,
    tenant_id   BIGINT NOT NULL,
    device_id   BIGINT NOT NULL,
    metric      TEXT NOT NULL,
    value       DOUBLE PRECISION NOT NULL,
    unit        TEXT NOT NULL
);

SELECT create_hypertable(
    'telemetry.metrics',
    'time'
);