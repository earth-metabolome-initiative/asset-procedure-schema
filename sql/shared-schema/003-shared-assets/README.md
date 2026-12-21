# Shared Assets

![Connetto resources](https://img.shields.io/badge/access-connetto_resources-blue)

Containers, commercial products, samples, devices, supplies, photographs and marking assets extend the core asset tables. Devices measure or process assets, supplies support operations, and marking assets identify things or locations.

## Schema conventions

- Use client-generated identifiers and primary-key extensions for model and asset subtypes. Include `organization_id`, `archived BOOLEAN NOT NULL DEFAULT FALSE` and a key to `resources (organization_id, id, archived)` with `ON UPDATE CASCADE ON DELETE CASCADE` on every table.
- Root resources also carry `project_id`, `table_name_id` and `kind` fixed to `'ownable'`. Their resource key includes `kind`, and `(id, project_id)` references `resources (id, parent_id)` with `ON UPDATE CASCADE ON DELETE CASCADE`. Names are unique within a project.
- Preserve composite foreign keys matching model identities to `asset_models.parent_model_id` and `assets.model_id`. Identity-defining model references have no `UPDATE` grant.
- Store quantities as `DOUBLE PRECISION` with units in their names, such as `mass_kg`, `volume_l` and `diameter_m`. Compatibility `quantity` is a maximum count.
- Register every table with `INSERT INTO table_names (id) VALUES ('<table_name>');`. Triggers never write another table.
- Include commercial models when vendor identity matters and commercial lots when batch traceability matters.

## Authorization

Every table grants `SELECT`, `INSERT` and `DELETE` to the caller kinds `authenticated`, `bot_installation` and `delegated`, with column-level `UPDATE` only for mutable non-key fields. Enable and force row-level security on each table.

Use permissive `<table>_select`, `<table>_insert`, `<table>_update` and `<table>_delete` policies with `(organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('<role>'::authz.role)) OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('<role>'::authz.role, TRUE))`. The roles are `reader`, `writer`, `writer` and `admin`, respectively, and the update policy exists only when an update grant exists.

A reference to a row that another organization may own holds that organization in `<reference>_organization_namespace_id` and `<reference>_organization_id`, and every key to the named row carries the pair. The insert and update policies apply the same test to the pair and to the reference with the role `reader`. A commercial lot names its commercial model as `parent_model`, so its pair is `parent_model_organization_namespace_id` and `parent_model_organization_id`.

Add restrictive `<table>_archived_insert`, `<table>_archived_update` and `<table>_archived_delete` policies using `NOT archived` and `NOT <reference>_archived` for granted writes. Each reference copy defaults to `FALSE` and keys `(<reference>_id, <reference>_archived)` to `<table> (id, archived)` with `ON UPDATE CASCADE`, backed by `UNIQUE (id, archived)` on the target. Mutable references reset their copy to `FALSE` before updates.

Add restrictive `<table>_blocked` for all commands using `NOT (organization_id IN (SELECT * FROM authz.blocking_organizations()))` in both `USING` and `WITH CHECK`.

## Required Migration Documentation

Each `up.sql` starts with `Migration:`, `Purpose:`, an `APS placement` tree rooted at connetto `resources` of kind `'ownable'`, and a `Commercial tables decision` stating whether vendor models and lots are needed. Put a short meaning-focused comment above each table and column for generated Rust documentation.

Choose a contiguous `NNN-<plural-stem-slug>` directory within the appropriate family and follow its `NAMING.md`.

## Codex prompt

```text
Create the requested asset family in sql/shared-schema/003-shared-assets/<TARGET_FOLDER>/up.sql.

Use the schema and authorization conventions in this README and the family's NAMING.md.
Include Migration, Purpose, APS placement rooted at resources of kind 'ownable', and Commercial tables decision in the header.
State whether vendor models and lots are needed.
Put one short meaning-focused comment above each table and column for generated Rust documentation.
Use PK-extension identities, organization/resource foreign keys, client-generated identifiers and unit-suffixed DOUBLE PRECISION quantities.
Register every table in table_names.
Grant only mutable columns for updates and enable and force RLS on every table.
Add reader/writer/admin policies through authz.organization_kinds_with and authz.residual_read_resources, the organization pair of every reference to a row another organization may own, restrictive archived write policies, and a restrictive organization-blocked policy for all commands.
Keep identity-defining model references immutable and retain composite model consistency foreign keys.
No trigger may write another table.
Add behavior coverage and report changed files, schema decisions and checks actually run.
```
