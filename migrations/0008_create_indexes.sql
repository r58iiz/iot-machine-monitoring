-- iam
CREATE INDEX idx_users_tenant ON iam.users(tenant_id);

-- assets
CREATE INDEX idx_edges_tenant ON assets.edges(tenant_id);
CREATE INDEX idx_devices_tenant ON assets.devices(tenant_id);
CREATE INDEX idx_devices_edge ON assets.devices(edge_id);

-- ops: alerts
CREATE INDEX idx_alerts_device ON ops.alerts(device_id);
CREATE INDEX idx_alerts_time ON ops.alerts(timestamp);
CREATE INDEX idx_alerts_unresolved ON ops.alerts(tenant_id, timestamp DESC) WHERE resolved = false;
CREATE INDEX idx_alerts_tenant_timestamp ON ops.alerts(tenant_id, timestamp DESC);

-- ops: edge_configs
CREATE INDEX idx_edge_configs_tenant ON ops.edge_configs(tenant_id);

-- ops: device_configs
CREATE INDEX idx_device_configs_device ON ops.device_configs(device_id);
CREATE INDEX idx_device_configs_tenant ON ops.device_configs(tenant_id);

-- ops: device_onboarding_pins
CREATE INDEX idx_pins_lookup ON ops.device_onboarding_pins(tenant_id, user_id, pin_code);
CREATE INDEX idx_pins_expires_at ON ops.device_onboarding_pins(expires_at);
CREATE INDEX idx_pins_active ON ops.device_onboarding_pins(tenant_id, user_id) WHERE used_at IS NULL;

-- ops: rules
CREATE INDEX idx_rules_tenant ON ops.rules(tenant_id);

-- telemetry
CREATE INDEX idx_metrics_tenant_device_time ON telemetry.metrics (tenant_id, device_id, time DESC);
CREATE INDEX idx_metrics_metric ON telemetry.metrics (metric);