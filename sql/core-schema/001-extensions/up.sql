-- PostGIS provides the `GEOGRAPHY` type that geolocation procedures record.
-- Its own schema keeps its relations and types out of catalog reads of the APS schemas.
-- The version is the one whose function signatures the grants below name.
-- App roles cast a point literal to a geography, and app roles and the APS
-- owner role compare two geographies when a trigger checks whether a
-- recorded position changed.
CREATE SCHEMA postgis;
CREATE EXTENSION postgis SCHEMA postgis VERSION '3.7.0';
GRANT USAGE ON SCHEMA postgis TO authenticated, bot_installation, delegated, aps_writer;
GRANT EXECUTE ON FUNCTION postgis.geography(postgis.geography, integer, boolean) TO authenticated, bot_installation, delegated;
GRANT EXECUTE ON FUNCTION postgis.geography_eq(postgis.geography, postgis.geography) TO authenticated, bot_installation, delegated, aps_writer;

-- `pg_ucumber` checks the UCUM units of values and converts between them.
CREATE EXTENSION pg_ucumber VERSION '0.1.0';
GRANT EXECUTE ON FUNCTION ucum_is_valid(TEXT), ucum_is_strict(TEXT), ucum_is_commensurable(TEXT, TEXT),
    ucum_is_same_unit(TEXT, TEXT), ucum_is_ratio_scale(TEXT), ucum_coherent_unit(TEXT),
    ucum_convert(DOUBLE PRECISION, TEXT, TEXT) TO authenticated, bot_installation, delegated, aps_writer;

-- `molecular_formulas` checks the molecular formulas of values.
CREATE EXTENSION molecular_formulas VERSION '0.4.0';
GRANT EXECUTE ON FUNCTION must_be_molecular_formula(TEXT) TO authenticated, bot_installation, delegated, aps_writer;
