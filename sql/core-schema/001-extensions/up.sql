-- PostGIS provides the `GEOGRAPHY` type that geolocation procedures record.
-- Its own schema keeps its relations and types out of catalog reads of the APS schemas.
-- The version is the one whose function signatures the grant below names.
CREATE SCHEMA postgis;
CREATE EXTENSION postgis SCHEMA postgis VERSION '3.7.0';
GRANT USAGE ON SCHEMA postgis TO authenticated, bot_installation, delegated;
GRANT EXECUTE ON FUNCTION postgis.geography(postgis.geography, integer, boolean) TO authenticated, bot_installation, delegated;
