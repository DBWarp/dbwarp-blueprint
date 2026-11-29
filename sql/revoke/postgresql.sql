-- =============================================================================
-- DBWarp Blueprint collector-role removal: PostgreSQL 13-18
-- =============================================================================
-- Run in the same target database used by the grant scripts. This revokes the
-- grants those scripts can apply, then drops each dedicated login role.
-- DROP ROLE fails closed if another database, owner default privilege, or
-- operator-added grant still depends on the role; inspect and revoke that
-- dependency explicitly rather than using DROP OWNED on a production system.

-- Match each tier's grant script. ALL covers non-system schemas. For selected
-- schemas copy its comma-separated identifier list, e.g. 'app, "Billing"'.
-- Use an empty string for a tier provisioned only through pg_read_all_data.
-- Grants identical to provisioning grants in that scope share one ACL entry.
\set standard_schemas ALL
\set enhanced_schemas ALL
\set ON_ERROR_STOP on
SELECT set_config('dbwarp.standard_schemas', :'standard_schemas', false),
       set_config('dbwarp.enhanced_schemas', :'enhanced_schemas', false);

DO $$
DECLARE
  role_name text;
  schema_name text;
  schema_scope text;
  schema_parts text[];
BEGIN
  FOREACH role_name IN ARRAY ARRAY[
    'dbwarp_blueprint_basic',
    'dbwarp_blueprint_standard',
    'dbwarp_blueprint_enhanced'
  ]
  LOOP
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = role_name) THEN
      -- Provisioning never uses WITH GRANT OPTION. Preserve such extensions.
      IF EXISTS (
        SELECT 1 FROM (
          SELECT datacl AS acl FROM pg_database WHERE datname = current_database()
          UNION ALL SELECT nspacl FROM pg_namespace WHERE nspacl IS NOT NULL
          UNION ALL SELECT relacl FROM pg_class WHERE relacl IS NOT NULL
        ) a CROSS JOIN LATERAL aclexplode(a.acl) g
        WHERE g.grantee = role_name::regrole AND g.is_grantable
      ) THEN
        RAISE EXCEPTION 'Review additional grant options for collector role %', role_name;
      END IF;
      EXECUTE format('REVOKE CONNECT ON DATABASE %I FROM %I', current_database(), role_name);

      schema_scope := CASE role_name
        WHEN 'dbwarp_blueprint_standard' THEN current_setting('dbwarp.standard_schemas')
        WHEN 'dbwarp_blueprint_enhanced' THEN current_setting('dbwarp.enhanced_schemas')
        ELSE ''
      END;
      IF EXISTS (
        SELECT 1 FROM pg_auth_members m
        JOIN pg_roles parent ON parent.oid = m.roleid
        WHERE (m.member = role_name::regrole AND
               (parent.rolname <> 'pg_read_all_data' OR m.admin_option OR role_name = 'dbwarp_blueprint_basic'))
           OR m.roleid = role_name::regrole
      ) THEN
        RAISE EXCEPTION 'Review additional memberships for collector role %', role_name;
      END IF;
      FOR schema_parts IN
        SELECT ARRAY[nspname::text] FROM pg_namespace
        WHERE schema_scope = 'ALL' AND nspname <> 'information_schema'
          AND nspname NOT LIKE 'pg\_%'
        UNION ALL
        -- Split only on commas outside quoted identifiers. parse_ident applies
        -- PostgreSQL folding and unescapes doubled quotes before %I quoting.
        SELECT parse_ident(item)
        FROM regexp_split_to_table(NULLIF(NULLIF(schema_scope, 'ALL'), ''),
                                   ',(?=(?:[^"]*"[^"]*")*[^"]*$)') AS item
        ORDER BY 1
      LOOP
        IF cardinality(schema_parts) <> 1 THEN
          RAISE EXCEPTION 'Expected a single schema identifier, got %', schema_parts;
        END IF;
        schema_name := schema_parts[1];
        EXECUTE format(
          'REVOKE SELECT ON ALL TABLES IN SCHEMA %I FROM %I',
          schema_name,
          role_name
        );
        EXECUTE format('REVOKE USAGE ON SCHEMA %I FROM %I', schema_name, role_name);
      END LOOP;

      IF EXISTS (SELECT 1 FROM pg_auth_members m JOIN pg_roles r ON r.oid = m.roleid
                 WHERE m.member = role_name::regrole AND r.rolname = 'pg_read_all_data') THEN
        EXECUTE format('REVOKE pg_read_all_data FROM %I', role_name);
      END IF;

      EXECUTE format('DROP ROLE %I', role_name);
    END IF;
  END LOOP;
END $$;
