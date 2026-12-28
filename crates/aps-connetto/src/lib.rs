//! The connetto live queries the APS procedure runner reads, each named by a
//! serializable descriptor that builds the same typed Diesel query natively
//! and in the browser.

use aps_app_installations::{
    Procedure, ProcedureAsset, ProcedureAssetKey, ProcedureKey, ProcedureParameterValue,
    ProcedureTemplateParameterKey, asset_model_ancestors, procedure_assets,
    procedure_parameter_values, procedures,
};
use aps_assets::{Asset, AssetKey, assets};
use aps_procedure_templates::{ProcedureTemplate, ProcedureTemplateKey, procedure_templates};
use aps_resources::{AssetModelKey, ResourceKey};
use connetto_client::{KeyedSpec, LiveQuery, LiveSpec, Watchable};
use connetto_core::traits::{MaybeSend, Transport};
use diesel::prelude::*;
use diesel_builders::GetColumnExt;

/// The `state_id` of a template a procedure may start from.
const PUBLISHED: &str = "published";

/// The published, unarchived templates of a project, by name and version.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PublishedTemplates {
    /// The project holding the templates.
    pub project: ResourceKey,
}

impl LiveSpec for PublishedTemplates {
    const NAME: &'static str = "aps_published_templates";
    type Row = ProcedureTemplate;
    type Handle = LiveQuery<ProcedureTemplate>;

    fn query<T>(&self) -> impl Watchable<T, Self::Row, Handle = Self::Handle> + use<T>
    where
        T: Transport + MaybeSend + 'static,
        T::Error: core::fmt::Display,
    {
        procedure_templates::table
            .filter(procedure_templates::project_namespace_id.eq(self.project.namespace_id))
            .filter(procedure_templates::project_id.eq(self.project.id))
            .filter(procedure_templates::state_id.eq(PUBLISHED))
            .filter(procedure_templates::archived.eq(false))
            .order((procedure_templates::name.asc(), procedure_templates::version.asc()))
            .select(ProcedureTemplate::as_select())
    }
}

impl KeyedSpec for PublishedTemplates {
    type Key = ProcedureTemplateKey;

    fn key(row: &ProcedureTemplate) -> ProcedureTemplateKey {
        ProcedureTemplateKey {
            namespace_id: row.get_column::<procedure_templates::namespace_id>(),
            id: row.get_column::<procedure_templates::id>(),
        }
    }
}

/// Every procedure of one run, the root included.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RunProcedures {
    /// The root procedure of the run.
    pub root: ProcedureKey,
}

impl LiveSpec for RunProcedures {
    const NAME: &'static str = "aps_run_procedures";
    type Row = Procedure;
    type Handle = LiveQuery<Procedure>;

    fn query<T>(&self) -> impl Watchable<T, Self::Row, Handle = Self::Handle> + use<T>
    where
        T: Transport + MaybeSend + 'static,
        T::Error: core::fmt::Display,
    {
        procedures::table
            .filter(procedures::root_procedure_namespace_id.eq(self.root.namespace_id))
            .filter(procedures::root_procedure_id.eq(self.root.id))
            .order((procedures::namespace_id.asc(), procedures::id.asc()))
            .select(Procedure::as_select())
    }
}

impl KeyedSpec for RunProcedures {
    type Key = ProcedureKey;

    fn key(row: &Procedure) -> ProcedureKey {
        ProcedureKey {
            namespace_id: row.get_column::<procedures::namespace_id>(),
            id: row.get_column::<procedures::id>(),
        }
    }
}

/// Every asset binding of the procedures of one run.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RunProcedureAssets {
    /// The root procedure of the run.
    pub root: ProcedureKey,
}

impl LiveSpec for RunProcedureAssets {
    const NAME: &'static str = "aps_run_procedure_assets";
    type Row = ProcedureAsset;
    type Handle = LiveQuery<ProcedureAsset>;

    fn query<T>(&self) -> impl Watchable<T, Self::Row, Handle = Self::Handle> + use<T>
    where
        T: Transport + MaybeSend + 'static,
        T::Error: core::fmt::Display,
    {
        procedure_assets::table
            .inner_join(
                procedures::table.on(procedure_assets::procedure_namespace_id
                    .eq(procedures::namespace_id)
                    .and(procedure_assets::procedure_id.eq(procedures::id))),
            )
            .filter(procedures::root_procedure_namespace_id.eq(self.root.namespace_id))
            .filter(procedures::root_procedure_id.eq(self.root.id))
            .order((procedure_assets::namespace_id.asc(), procedure_assets::id.asc()))
            .select(ProcedureAsset::as_select())
    }
}

impl KeyedSpec for RunProcedureAssets {
    type Key = ProcedureAssetKey;

    fn key(row: &ProcedureAsset) -> ProcedureAssetKey {
        ProcedureAssetKey {
            namespace_id: row.get_column::<procedure_assets::namespace_id>(),
            id: row.get_column::<procedure_assets::id>(),
        }
    }
}

/// Every parameter value of the procedures of one run.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RunParameterValues {
    /// The root procedure of the run.
    pub root: ProcedureKey,
}

impl LiveSpec for RunParameterValues {
    const NAME: &'static str = "aps_run_parameter_values";
    type Row = ProcedureParameterValue;
    type Handle = LiveQuery<ProcedureParameterValue>;

    fn query<T>(&self) -> impl Watchable<T, Self::Row, Handle = Self::Handle> + use<T>
    where
        T: Transport + MaybeSend + 'static,
        T::Error: core::fmt::Display,
    {
        procedure_parameter_values::table
            .inner_join(
                procedures::table.on(procedure_parameter_values::procedure_namespace_id
                    .eq(procedures::namespace_id)
                    .and(procedure_parameter_values::procedure_id.eq(procedures::id))),
            )
            .filter(procedures::root_procedure_namespace_id.eq(self.root.namespace_id))
            .filter(procedures::root_procedure_id.eq(self.root.id))
            .order((
                procedure_parameter_values::procedure_namespace_id.asc(),
                procedure_parameter_values::procedure_id.asc(),
                procedure_parameter_values::parameter_namespace_id.asc(),
                procedure_parameter_values::parameter_id.asc(),
            ))
            .select(ProcedureParameterValue::as_select())
    }
}

impl KeyedSpec for RunParameterValues {
    type Key = (ProcedureKey, ProcedureTemplateParameterKey);

    fn key(row: &ProcedureParameterValue) -> (ProcedureKey, ProcedureTemplateParameterKey) {
        (
            ProcedureKey {
                namespace_id: row
                    .get_column::<procedure_parameter_values::procedure_namespace_id>(),
                id: row.get_column::<procedure_parameter_values::procedure_id>(),
            },
            ProcedureTemplateParameterKey {
                procedure_template_namespace_id:
                    row.get_column::<procedure_parameter_values::procedure_template_namespace_id>(),
                procedure_template_id: row
                    .get_column::<procedure_parameter_values::procedure_template_id>(),
                namespace_id: row
                    .get_column::<procedure_parameter_values::parameter_namespace_id>(),
                id: row.get_column::<procedure_parameter_values::parameter_id>(),
            },
        )
    }
}

/// The unarchived assets a slot of the given model accepts, those whose model
/// is the slot's model or descends from it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BindingCandidates {
    /// The asset model of the slot.
    pub model: AssetModelKey,
}

impl LiveSpec for BindingCandidates {
    const NAME: &'static str = "aps_binding_candidates";
    type Row = Asset;
    type Handle = LiveQuery<Asset>;

    fn query<T>(&self) -> impl Watchable<T, Self::Row, Handle = Self::Handle> + use<T>
    where
        T: Transport + MaybeSend + 'static,
        T::Error: core::fmt::Display,
    {
        assets::table
            .inner_join(
                asset_model_ancestors::table.on(assets::model_namespace_id
                    .eq(asset_model_ancestors::descendant_model_namespace_id)
                    .and(assets::model_id.eq(asset_model_ancestors::descendant_model_id))),
            )
            .filter(asset_model_ancestors::ancestor_model_namespace_id.eq(self.model.namespace_id))
            .filter(asset_model_ancestors::ancestor_model_id.eq(self.model.id))
            .filter(assets::archived.eq(false))
            .order((assets::name.asc(), assets::namespace_id.asc(), assets::id.asc()))
            .select(Asset::as_select())
    }
}

impl KeyedSpec for BindingCandidates {
    type Key = AssetKey;

    fn key(row: &Asset) -> AssetKey {
        AssetKey {
            namespace_id: row.get_column::<assets::namespace_id>(),
            id: row.get_column::<assets::id>(),
        }
    }
}
