use serde::Serialize;

use crate::entities::{input_rich_block::InputRichBlock, rich_text::RichText};

/// A block quotation, corresponding to the HTML tag `<blockquote>` with the custom attribute `"expandable"`.
///
/// API Reference: [link](https://core.telegram.org/bots/api/#inputrichblockexpandableblockquotation)
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename = "expandable_blockquote", tag = "type")]
pub struct InputRichBlockExpandableBlockQuotation {
    /// Content of the block
    pub blocks: Vec<InputRichBlock>,

    /// *Optional*. Credit of the block
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit: Option<Box<RichText>>,
}

// Divider: all content below this line will be preserved after code regen
//
use crate::entities::misc::input_file::GetFiles;

impl GetFiles for InputRichBlockExpandableBlockQuotation {
    async fn form(
        &self,
        form: reqwest::multipart::Form,
    ) -> Result<reqwest::multipart::Form, std::io::Error> {
        let mut form = form;
        for block in &self.blocks {
            form = block.form(form).await?;
        }
        Ok(form)
    }
}
