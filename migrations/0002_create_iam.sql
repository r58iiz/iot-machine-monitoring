CREATE TYPE iam.user_role AS ENUM (
    'admin',
    'operator',
    'viewer'
);

CREATE TABLE iam.tenants (
    id          BIGSERIAL PRIMARY KEY,
    uuid        UUID NOT NULL UNIQUE DEFAULT uuidv7(),
    name        TEXT NOT NULL,
    slug TEXT NOT NULL UNIQUE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE iam.users (
    id          BIGSERIAL PRIMARY KEY,
    uuid        UUID NOT NULL UNIQUE DEFAULT uuidv7(),
    tenant_id   BIGINT NOT NULL,
    email       TEXT NOT NULL,
    password    TEXT NOT NULL,
    role        iam.user_role NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE (tenant_id, email)
);