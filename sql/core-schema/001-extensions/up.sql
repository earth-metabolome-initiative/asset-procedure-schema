-- PostGIS provides the `GEOGRAPHY` type that geolocation procedures record.
-- The version is the one whose function signatures the grants below name.
-- App roles cast a point literal to a geography, and app roles and the APS
-- owner role compare two geographies when a trigger checks whether a
-- recorded position changed.
CREATE EXTENSION IF NOT EXISTS postgis VERSION '3.7.0';
GRANT EXECUTE ON FUNCTION geography(geography, integer, boolean) TO authenticated, bot_installation, delegated;
GRANT EXECUTE ON FUNCTION geography_eq(geography, geography) TO authenticated, bot_installation, delegated, aps_writer;
