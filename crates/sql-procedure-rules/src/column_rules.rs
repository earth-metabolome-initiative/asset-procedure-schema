//! Asset model column naming in typed procedure and template tables.

use sql_traits::traits::{ColumnLike, DatabaseLike, ForeignKeyLike};
use sqlippy::{
    error::Interruption,
    traits::{ColumnRule, Reporter},
};

use crate::table_rules::{descendant, named_root, typed};

declare_rule!(
    AssetModelColumnNaming,
    "Columns referencing asset model identities in typed subtypes end in `_model_namespace_id` and `_model_id`, and those holding the organization of the model end in `_model_organization_namespace_id` and `_model_organization_id`, except archive companions.",
    "asset_model_column_naming",
    "CREATE TABLE asset_models (namespace_id INT, id INT, PRIMARY KEY (namespace_id, id)); CREATE TABLE procedure_templates (namespace_id INT, id INT, PRIMARY KEY (namespace_id, id)); CREATE TABLE typed (namespace_id INT, id INT, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES procedure_templates(namespace_id, id), tool_namespace_id INT, tool_id INT, FOREIGN KEY (tool_namespace_id, tool_id) REFERENCES asset_models(namespace_id, id));",
    "CREATE TABLE asset_models (namespace_id INT, id INT, PRIMARY KEY (namespace_id, id)); CREATE TABLE procedure_templates (namespace_id INT, id INT, PRIMARY KEY (namespace_id, id)); CREATE TABLE typed (namespace_id INT, id INT, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES procedure_templates(namespace_id, id), tool_model_namespace_id INT, tool_model_id INT, FOREIGN KEY (tool_model_namespace_id, tool_model_id) REFERENCES asset_models(namespace_id, id));"
);

impl<DB: DatabaseLike> ColumnRule for AssetModelColumnNaming<DB> {
    type Database = DB;
    fn check_column(
        &self,
        database: &DB,
        column: &DB::Column,
        reporter: &mut Reporter<'_, DB>,
    ) -> Result<(), Interruption> {
        if !typed(database, column.table(database))? {
            return Ok(());
        }
        for foreign_key in column.foreign_keys(database)? {
            let referenced = foreign_key.referenced_table(database)?;
            if named_root(referenced, "asset_models")
                || descendant(database, referenced, "asset_models")?
            {
                let suffix = match foreign_key
                    .referenced_column_for_host_column(database, column)?
                    .map(ColumnLike::column_name)
                {
                    Some("archived") => continue,
                    Some("organization_namespace_id") => "_model_organization_namespace_id",
                    Some("organization_id") => "_model_organization_id",
                    Some(name) if name == "namespace_id" || name.ends_with("_namespace_id") => {
                        "_model_namespace_id"
                    }
                    _ => "_model_id",
                };
                if column.column_name().ends_with(suffix) {
                    continue;
                }
                reporter.column(
                    column,
                    format!("Asset model column must end with {suffix}."),
                    format!("Rename the column with the {suffix} suffix."),
                )?;
                break;
            }
        }
        Ok(())
    }
}
