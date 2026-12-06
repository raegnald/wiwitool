//! Minecraft pack generator for invisible item frame crafting recipes.

use std::io::{Seek, Write};

use serde_json::{Value, json};

use crate::error::EngineError;
use crate::log::LogSinkExt;
use crate::pack::{MinecraftId, Pack, PackContext};

pub struct InvisibleItemFramesPack {
    namespace: String,
    enabled: bool,
}

impl InvisibleItemFramesPack {
    pub fn new(namespace: impl Into<String>, enabled: bool) -> Self {
        Self {
            namespace: namespace.into(),
            enabled,
        }
    }
}

impl Pack for InvisibleItemFramesPack {
    fn name(&self) -> &'static str {
        "item_frames"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn write_data<W: Write + Seek>(
        &self,
        ctx: &mut PackContext<'_, W>,
    ) -> Result<(), EngineError> {
        let ns = MinecraftId::sanitize_namespace(&self.namespace)?;

        ctx.log.info(
            "item_frames",
            format!("Writing invisible item frame recipes in '{ns}'"),
        );

        let regular = format!("data/{ns}/recipe/invisible_item_frame.json");
        let glowing =
            format!("data/{ns}/recipe/invisible_glowing_item_frame.json");

        ctx.writer.write_json(
            &regular,
            &recipe_json("minecraft:item_frame", "Invisible Item Frame"),
        )?;

        ctx.writer.write_json(
            &glowing,
            &recipe_json(
                "minecraft:glow_item_frame",
                "Invisible Glow Item Frame",
            ),
        )?;

        Ok(())
    }

    fn write_resource<W: Write + Seek>(
        &self,
        _ctx: &mut PackContext<'_, W>,
    ) -> Result<(), EngineError> {
        Ok(())
    }
}

fn recipe_json(item_id: &str, display_name: &str) -> Value {
    json!({
        "type": "minecraft:crafting_shapeless",
        "ingredients": [
            item_id,
            "minecraft:glass_pane",
            "minecraft:fermented_spider_eye",
            "minecraft:golden_carrot",
        ],
        "result": {
            "id": item_id,
            "components": {
                "minecraft:item_name": display_name,
                "minecraft:entity_data": {
                    "id": item_id,
                    "Invisible": true,
                },
            },
            "count": 1,
        },
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use std::io::{Cursor, Read};

    use zip::ZipArchive;

    use super::*;
    use crate::log::RingLog;
    use crate::pack::PackWriter;

    #[test]
    fn writes_both_invisible_item_frame_recipes() {
        let pack = InvisibleItemFramesPack::new("Demo Pack", true);
        let mut writer = PackWriter::new(Cursor::new(Vec::new()));
        let mut log = RingLog::default();

        {
            let mut ctx = PackContext {
                writer: &mut writer,
                log: &mut log,
            };

            pack.write_data(&mut ctx).unwrap();
            pack.write_resource(&mut ctx).unwrap();
        }

        let cursor = writer.finish().unwrap();
        let mut archive = ZipArchive::new(cursor).unwrap();

        assert_eq!(archive.len(), 2);

        let mut text = String::new();
        archive
            .by_name("data/demo_pack/recipe/invisible_item_frame.json")
            .unwrap()
            .read_to_string(&mut text)
            .unwrap();

        let parsed: Value = serde_json::from_str(&text).unwrap();

        assert_eq!(parsed["type"], "minecraft:crafting_shapeless");
        assert_eq!(
            parsed["result"]["components"]["minecraft:entity_data"]["Invisible"],
            true
        );
    }
}
