-- =============================================================================
-- dbwarp-blueprint least-privilege grants: PostgreSQL 13-18
-- Tier: ENHANCED  (STANDARD + non-table artifact inventory, --artifact-detail analyzed)
-- =============================================================================
-- Authorizes this command:
--
--   dbwarp-blueprint --connect postgresql://dbwarp_blueprint_enhanced@HOST/DBNAME --schema app \
--       --password-file /etc/dbwarp/db.pass --artifact-detail analyzed \
--       --measure-compression --yes --sample-rows 1000 --max-wall-secs 300 \
--       --out blueprint.toml --audit-log blueprint.audit.txt
--
-- PostgreSQL needs NO privilege beyond STANDARD for the enhanced inventory.
-- Every artifact catalog the collector reads (pg_proc, pg_rewrite, pg_trigger,
-- pg_policy, pg_event_trigger, pg_extension, pg_foreign_server/_table,
-- pg_publication(_rel), pg_subscription [only non-secret columns are selected;
-- PostgreSQL 13 uses subdbid/subname because its protected hidden OID would
-- otherwise require relation-wide access; subconninfo is never selected],
-- pg_tablespace, pg_type, pg_attrdef, pg_depend, pg_language) and every
-- definition function it calls in analyzed mode (pg_get_viewdef,
-- pg_get_functiondef, pg_get_triggerdef, pg_get_ruledef, pg_get_constraintdef,
-- pg_get_expr) is readable by PUBLIC. A CONNECT-only role can read all of
-- them; only row samples and pg_stats need the grants below.
-- --artifact-detail graph and analyzed require --yes; summary does not, though
-- a non-interactive run still needs --yes to answer the pre-flight prompt.
--
-- Adds to BASIC (same as STANDARD): USAGE on the in-scope schemas and SELECT, so
-- pg_stats rows become visible (observed widths) and the bounded samples run:
--   SELECT LEFT(col::text,N), ... FROM s.t TABLESAMPLE ... LIMIT N
--   (bounded projection with LIMIT N fallback)
--   single-column TABLESAMPLE ... LIMIT 32 style probes
--
-- Scope rule: make --schema match the edited schema list below. Omitting the
-- selector retains the broader walk of every visible non-system schema. A
-- selected table the account cannot read yields DBP1407W and fails the
-- standard-tier acceptance criteria.
--
-- PRE-CAPTURE REQUIREMENTS (full engine/tier matrix: ../README.md): complete
-- STANDARD preparation, keep DDL stable, and approve transient definition
-- reads plus database-wide artifact families before analyzed detail. Have the
-- owner/DBA run ANALYZE after material loads when auto-analyze is not current;
-- do not grant MAINTAIN/BYPASSRLS to this account. Repeat --schema for approved
-- cross-schema dependencies. Database-wide artifact counts remain in scope.
--
-- NOT granted by this script: any write, DDL, sequence, replication, superuser,
-- BYPASSRLS, pg_read_all_stats or pg_monitor privilege. Audit pre-existing role
-- memberships and PUBLIC ACLs separately; PostgreSQL 13/14 defaults may allow
-- PUBLIC to create in schema public. Row-level security still applies.
-- Note: "ON ALL TABLES IN SCHEMA" also covers ordinary views and foreign
-- tables that Blueprint does not sample (read-only; broader than the literal
-- ordinary-table/leaf-partition/materialized-view minimum).
--
-- Protect any edited copy containing a password; do not commit or share it.
-- Remove that copy after use according to your secure-disposal policy.
--
-- Run ONCE, connected to the TARGET database as a superuser or its owner:
--     psql "postgresql://postgres@HOST/DBNAME" -f enhanced.sql
-- Requires psql 10+ (uses \if). Re-running is safe.
-- =============================================================================

-- ---- EDIT THESE LINES -------------------------------------------------------
\set role     dbwarp_blueprint_enhanced
\set password 'CHANGE-ME'
\set schemas  ALL
--   ALL  = every non-system schema in this database (for an unscoped run).
--   Or an explicit comma-separated identifier list, e.g.  \set schemas 'app, billing'
--   Quote mixed-case names inside the list:                \set schemas '"App", billing'
\set use_pg_read_all_data false
--   true = grant the predefined pg_read_all_data role (PostgreSQL 14+) instead
--   of per-schema grants. Low maintenance (covers future tables) but it is
--   CLUSTER-WIDE: it reads every table/view/sequence in every database this
--   role can CONNECT to. Use only on a dedicated instance or with CONNECT
--   revoked from PUBLIC on the other databases.
-- -----------------------------------------------------------------------------

\set ON_ERROR_STOP on
SELECT current_database() AS database \gset
SELECT :'password' IN ('', 'CHANGE-ME') AS password_unchanged \gset
\if :password_unchanged
  DO $$ BEGIN RAISE EXCEPTION 'Set the collector password before running this script'; END $$;
\endif

SELECT NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = :'role') AS role_missing \gset
\if :role_missing
  CREATE ROLE :"role" LOGIN PASSWORD :'password'
    NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS;
\else
  ALTER ROLE :"role" WITH LOGIN PASSWORD :'password'
    NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS;
\endif

GRANT CONNECT ON DATABASE :"database" TO :"role";

\if :use_pg_read_all_data
  GRANT pg_read_all_data TO :"role";
\else
  SELECT :'schemas' = 'ALL' AS all_schemas \gset
  \if :all_schemas
    -- psql variables are not expanded inside $$ bodies; pass the role via a GUC.
    SELECT set_config('dbwarp.grant_role', :'role', false);
    DO $$
    DECLARE s text;
    BEGIN
      FOR s IN SELECT nspname FROM pg_namespace
               WHERE nspname <> 'information_schema' AND nspname NOT LIKE 'pg\_%'
               ORDER BY nspname
      LOOP
        EXECUTE format('GRANT USAGE ON SCHEMA %I TO %I', s, current_setting('dbwarp.grant_role'));
        EXECUTE format('GRANT SELECT ON ALL TABLES IN SCHEMA %I TO %I', s, current_setting('dbwarp.grant_role'));
      END LOOP;
    END $$;
  \else
    GRANT USAGE ON SCHEMA :schemas TO :"role";
    GRANT SELECT ON ALL TABLES IN SCHEMA :schemas TO :"role";
  \endif
\endif

-- Optional (run as EACH table-owning role, not included in the minimum):
-- future tables created by that owner become readable without a new grant.
--   ALTER DEFAULT PRIVILEGES FOR ROLE application_owner IN SCHEMA app
--       GRANT SELECT ON TABLES TO dbwarp_blueprint_enhanced;

-- ---- verification (informational) ------------------------------------------
\echo
\echo '--- dbwarp-blueprint ENHANCED tier applied for role' :role 'on database' :database
\echo '--- sampled relations per schema and how many the role can SELECT:'
SELECT n.nspname AS schema,
       count(*) AS tables,
       count(*) FILTER (WHERE has_table_privilege(:'role', c.oid, 'SELECT')) AS readable
FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
WHERE c.relkind IN ('r','m') AND n.nspname <> 'information_schema' AND n.nspname NOT LIKE 'pg\_%'
GROUP BY 1 ORDER BY 1;
