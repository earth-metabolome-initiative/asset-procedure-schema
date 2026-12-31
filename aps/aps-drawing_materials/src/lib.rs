#[derive(
    Clone,
    Default,
    Debug,
    PartialOrd,
    PartialEq,
    ::serde::Serialize,
    ::serde::Deserialize,
    ::diesel::Queryable,
    ::diesel::Selectable,
    ::diesel::Identifiable,
    ::diesel_builders::prelude::TableModel,
)]
/// Materials a drawing may name in the `data-material` attribute of its SVG,
/// and how a procedure animation breaks and mixes them. The numbers are in the
/// units of a drawing and are no measured property of an asset.
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(table_name = drawing_materials)]
pub struct DrawingMaterial {
    /// Material name, as a drawing states it.
    id: String,
    /// Energy one drawing unit of crack takes.
    toughness: f64,
    /// Side in drawing units of the square the smallest chip covers, under
    /// which the material is powder.
    smallest: f64,
    /// Seconds a grain moves under a stirred liquid before the liquid takes it
    /// up.
    uptake_s: f64,
}
impl ::diesel_builders::ValidateColumn<drawing_materials::id>
    for <drawing_materials::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(id: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if id.is_empty() {
            return Err(::validation_errors::ValidationError::empty(
                <crate::drawing_materials::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::drawing_materials::id::NAME,
            ));
        }
        if id.chars().count() > 63usize {
            return Err(::validation_errors::ValidationError::exceeds_max_length(
                <crate::drawing_materials::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::drawing_materials::id::NAME,
                63usize,
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<drawing_materials::toughness>
    for <drawing_materials::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(toughness: &f64) -> Result<(), Self::Error> {
        use diesel::Column;
        if ::sql_values::postgres::PgFloat8::from(*toughness)
            <= ::sql_values::postgres::PgFloat8::from(0f64)
        {
            return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                <crate::drawing_materials::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::drawing_materials::toughness::NAME,
                0f64,
            ));
        }
        if ::sql_values::postgres::PgFloat8::from(*toughness)
            >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
        {
            return Err(::validation_errors::ValidationError::check_violated(
                <crate::drawing_materials::table as ::diesel_builders::TableExt>::TABLE_NAME,
                &[crate::drawing_materials::toughness::NAME],
                "toughness < 'Infinity'::DOUBLE PRECISION",
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<drawing_materials::smallest>
    for <drawing_materials::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(smallest: &f64) -> Result<(), Self::Error> {
        use diesel::Column;
        if ::sql_values::postgres::PgFloat8::from(*smallest)
            <= ::sql_values::postgres::PgFloat8::from(0f64)
        {
            return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                <crate::drawing_materials::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::drawing_materials::smallest::NAME,
                0f64,
            ));
        }
        if ::sql_values::postgres::PgFloat8::from(*smallest)
            >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
        {
            return Err(::validation_errors::ValidationError::check_violated(
                <crate::drawing_materials::table as ::diesel_builders::TableExt>::TABLE_NAME,
                &[crate::drawing_materials::smallest::NAME],
                "smallest < 'Infinity'::DOUBLE PRECISION",
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::ValidateColumn<drawing_materials::uptake_s>
    for <drawing_materials::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(uptake_s: &f64) -> Result<(), Self::Error> {
        use diesel::Column;
        if ::sql_values::postgres::PgFloat8::from(*uptake_s)
            <= ::sql_values::postgres::PgFloat8::from(0f64)
        {
            return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                <crate::drawing_materials::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::drawing_materials::uptake_s::NAME,
                0f64,
            ));
        }
        if ::sql_values::postgres::PgFloat8::from(*uptake_s)
            >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
        {
            return Err(::validation_errors::ValidationError::check_violated(
                <crate::drawing_materials::table as ::diesel_builders::TableExt>::TABLE_NAME,
                &[crate::drawing_materials::uptake_s::NAME],
                "uptake_s < 'Infinity'::DOUBLE PRECISION",
            ));
        }
        Ok(())
    }
}
