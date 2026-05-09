-- iam.users -> iam.tenants
ALTER TABLE iam.users
    ADD CONSTRAINT fk_users_tenant
    FOREIGN KEY (tenant_id)
    REFERENCES iam.tenants(id)
    ON DELETE CASCADE;

-- assets.edges -> iam.tenants
ALTER TABLE assets.edges
    ADD CONSTRAINT fk_edges_tenant
    FOREIGN KEY (tenant_id)
    REFERENCES iam.tenants(id)
    ON DELETE CASCADE;

-- assets.devices -> iam.tenants
ALTER TABLE assets.devices
    ADD CONSTRAINT fk_devices_tenant
    FOREIGN KEY (tenant_id)
    REFERENCES iam.tenants(id)
    ON DELETE CASCADE;

-- assets.devices -> assets.edges
ALTER TABLE assets.devices
    ADD CONSTRAINT fk_devices_edge
    FOREIGN KEY (edge_id)
    REFERENCES assets.edges(id)
    ON DELETE CASCADE;