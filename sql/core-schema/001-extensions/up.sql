-- PostGIS provides the `GEOGRAPHY` type that geolocation procedures record.
-- The version is the one whose function signatures the grants below name.
-- App roles cast a point literal to a geography, and app roles and the APS
-- owner role compare two geographies when a trigger checks whether a
-- recorded position changed.
CREATE EXTENSION IF NOT EXISTS postgis VERSION '3.7.0';
CREATE EXTENSION IF NOT EXISTS pg_ucumber VERSION '0.1.0';
GRANT EXECUTE ON FUNCTION ucum_is_valid(TEXT), ucum_is_strict(TEXT), ucum_is_commensurable(TEXT, TEXT),
    ucum_is_same_unit(TEXT, TEXT), ucum_is_ratio_scale(TEXT), ucum_coherent_unit(TEXT),
    ucum_convert(DOUBLE PRECISION, TEXT, TEXT) TO authenticated, bot_installation, delegated, aps_writer;
GRANT EXECUTE ON FUNCTION geography(geography, integer, boolean) TO authenticated, bot_installation, delegated;
GRANT EXECUTE ON FUNCTION geography_eq(geography, geography) TO authenticated, bot_installation, delegated, aps_writer;
