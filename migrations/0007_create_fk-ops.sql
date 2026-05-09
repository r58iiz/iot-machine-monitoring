-- ops.edge_configs -> iam.tenants
ALTER TABLE ops.edge_configs
    ADD CONSTRAINT fk_edge_configs_tenant
    FOREIGN KEY (tenant_id)
    REFERENCES iam.tenants(id)
    ON DELETE CASCADE;

-- ops.edge_configs -> assets.edges
ALTER TABLE ops.edge_configs
    ADD CONSTRAINT fk_edge_configs_edge
    FOREIGN KEY (edge_id)
    REFERENCES assets.edges(id)
    ON DELETE CASCADE;

-- ops.device_configs -> iam.tenants
ALTER TABLE ops.device_configs
    ADD CONSTRAINT fk_device_configs_tenant
    FOREIGN KEY (tenant_id)
    REFERENCES iam.tenants(id)
    ON DELETE CASCADE;

-- ops.device_configs -> assets.devices
ALTER TABLE ops.device_configs
    ADD CONSTRAINT fk_device_configs_device
    FOREIGN KEY (device_id)
    REFERENCES assets.devices(id)
    ON DELETE CASCADE;

-- ops.rules -> iam.tenants
ALTER TABLE ops.rules
    ADD CONSTRAINT fk_rules_tenant
    FOREIGN KEY (tenant_id)
    REFERENCES iam.tenants(id)
    ON DELETE CASCADE;

-- ops.alerts -> iam.tenants
ALTER TABLE ops.alerts
    ADD CONSTRAINT fk_alerts_tenant
    FOREIGN KEY (tenant_id)
    REFERENCES iam.tenants(id)
    ON DELETE CASCADE;

-- ops.alerts -> assets.devices
ALTER TABLE ops.alerts
    ADD CONSTRAINT fk_alerts_device
    FOREIGN KEY (device_id)
    REFERENCES assets.devices(id)
    ON DELETE CASCADE;