-- Function/procedure to update `updated_at`
CREATE OR REPLACE FUNCTION set_updated_at()
RETURNS TRIGGER
AS $$
BEGIN
  NEW.updated_at = NOW();
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- iam: updated_at trigger
CREATE TRIGGER trigger_iam_tenants_set_updated_at
    BEFORE UPDATE ON iam.tenants
    FOR EACH ROW
    EXECUTE PROCEDURE set_updated_at();
CREATE TRIGGER trigger_iam_users_set_updated_at
    BEFORE UPDATE ON iam.users
    FOR EACH ROW
    EXECUTE PROCEDURE set_updated_at();

-- assets: updated_at trigger
CREATE TRIGGER trigger_assets_edges_set_updated_at
    BEFORE UPDATE ON assets.edges
    FOR EACH ROW
    EXECUTE PROCEDURE set_updated_at();
CREATE TRIGGER trigger_assets_devices_set_updated_at
    BEFORE UPDATE ON assets.devices
    FOR EACH ROW
    EXECUTE PROCEDURE set_updated_at();

-- ops: updated_at trigger
CREATE TRIGGER trigger_ops_edge_configs_set_updated_at
    BEFORE UPDATE ON ops.edge_configs
    FOR EACH ROW
    EXECUTE PROCEDURE set_updated_at();
CREATE TRIGGER trigger_ops_device_configs_set_updated_at
    BEFORE UPDATE ON ops.device_configs
    FOR EACH ROW
    EXECUTE PROCEDURE set_updated_at();