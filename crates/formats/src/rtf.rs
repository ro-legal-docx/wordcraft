//! Rich Text Format (`.rtf`) import and export via `craft-rtf`, including per-section
//! default/first/even header/footer stories and the document-wide facing-page setting.

use wordcraft_doc::Document;

use crate::{from_shared, to_shared};

pub fn import(bytes: &[u8]) -> Result<Document, String> {
    let shared = craft_rtf::doc::import(bytes)?;
    from_shared(shared)
}

pub fn parse(bytes: &[u8]) -> Result<crate::model::Flow, String> {
    let shared = craft_rtf::doc::import(bytes)?;
    Ok(craft_flow::from_doc(&shared))
}

pub fn export(doc: &Document) -> Result<String, String> {
    Ok(craft_rtf::doc::export(&to_shared(doc)?))
}
