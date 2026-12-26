-- Owns the helpers that lock the template, procedure and asset rows a guard's check reads.
CREATE ROLE aps_writer NOLOGIN BYPASSRLS;
-- Every session resolves the PostGIS types and functions in schema `postgis` without qualifying them.
ALTER ROLE ALL SET search_path = "$user", public, postgis;
