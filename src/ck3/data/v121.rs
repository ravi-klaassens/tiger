//! Databases introduced in CK3 1.20 and 1.21.
//!
//! `District`, `Rite` and `Tenet` are validated against their `.info` documentation.
//! The other databases are only loaded, so that references to their keys resolve;
//! their contents are not validated yet.

use crate::block::Block;
use crate::ck3::data::religions::validate_tenet_selection_pair;
use crate::ck3::modif::ModifKinds;
use crate::ck3::validate::{validate_cost, validate_traits};
use crate::context::ScopeContext;
use crate::db::{Db, DbKind};
use crate::desc::validate_desc;
use crate::everything::Everything;
use crate::game::GameFlags;
use crate::item::{Item, ItemLoader};
use crate::modif::validate_modifs;
use crate::scopes::Scopes;
use crate::token::Token;
use crate::tooltipped::Tooltipped;
use crate::validate::validate_possibly_named_color;
use crate::validator::Validator;

/// A database whose items are registered but whose contents are not validated yet.
#[derive(Clone, Debug)]
pub struct Unvalidated {}

impl DbKind for Unvalidated {
    fn validate(&self, _key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        // TODO: validate the contents once the format is documented in tiger
        vd.no_warn_remaining();
    }
}

macro_rules! unvalidated_db {
    ($fn_name:ident, $item:expr) => {
        fn $fn_name(db: &mut Db, key: Token, block: Block) {
            db.add($item, key, block, Box::new(Unvalidated {}));
        }
        inventory::submit! {
            ItemLoader::Normal(GameFlags::Ck3, $item, $fn_name)
        }
    };
}

unvalidated_db!(add_confederation_aspiration, Item::ConfederationAspiration);
unvalidated_db!(add_county_potential_trade_good, Item::CountyPotentialTradeGood);
unvalidated_db!(add_holding_sprawl_graphics, Item::HoldingSprawlGraphics);
unvalidated_db!(add_holding_sprawl_pattern, Item::HoldingSprawlPattern);
unvalidated_db!(add_modifier_icon, Item::ModifierIcon);
unvalidated_db!(add_morpheme_strip_rule, Item::MorphemeStripRule);
unvalidated_db!(add_puppet_action, Item::PuppetAction);
unvalidated_db!(add_puppet_type, Item::PuppetType);
unvalidated_db!(add_road_modifier, Item::RoadModifier);
unvalidated_db!(add_road_type, Item::RoadType);
unvalidated_db!(add_spiritual_fulfillment, Item::SpiritualFulfillment);
unvalidated_db!(add_title_type, Item::TitleType);
unvalidated_db!(add_trade_good, Item::TradeGood);
unvalidated_db!(add_trade_good_category, Item::TradeGoodCategory);
unvalidated_db!(add_trade_goods_gfx, Item::TradeGoodsGfx);
unvalidated_db!(add_trade_market_toll_level, Item::TradeMarketTollLevel);
unvalidated_db!(add_trade_task, Item::TradeTask);

fn district_sc(key: &Token) -> ScopeContext {
    let mut sc = ScopeContext::new(Scopes::Province, key);
    sc.define_name("holder", Scopes::Character, key);
    sc.define_name("county", Scopes::LandedTitle, key);
    sc
}

#[derive(Clone, Debug)]
pub struct District {}

inventory::submit! {
    ItemLoader::Normal(GameFlags::Ck3, Item::District, District::add)
}

impl District {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::District, key, block, Box::new(Self {}));
    }
}

impl DbKind for District {
    fn validate(&self, _key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        vd.multi_field_validated_block("triggered_name", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_trigger_builder("trigger", Tooltipped::No, district_sc);
            vd.field_item("reference", Item::Localization);
        });
        vd.multi_field_validated_block("background", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_trigger_builder("trigger", Tooltipped::No, district_sc);
            vd.field_item("reference", Item::File);
        });
        vd.field_choice(
            "type",
            &[
                "regular",
                "special",
                "duchy_capital",
                "holding",
                "great_district",
                "trade_post",
                "entrepot",
                // used in vanilla but not in the docs
                "resource",
                "legendary",
            ],
        );
        vd.field_validated("color", validate_possibly_named_color);
        vd.field_item("primary_building", Item::Building);
        vd.field_bool("can_be_replaced");
        vd.field_list_items("buildings", Item::Building);
        vd.field_item("unlocked_by", Item::District);
        vd.multi_field_block("assets"); // TODO: same as building assets
        vd.multi_field_block("asset");

        vd.field_trigger_builder("is_enabled", Tooltipped::FailuresOnly, district_sc);
        vd.field_trigger_builder("can_rebuild", Tooltipped::Yes, district_sc);
        vd.field_validated_block_rooted("rebuild_cost", Scopes::Character, validate_cost);
        vd.field_trigger_builder("can_construct_potential", Tooltipped::No, district_sc);
        vd.field_trigger_builder(
            "can_construct_showing_failures_only",
            Tooltipped::FailuresOnly,
            district_sc,
        );
        vd.field_trigger_builder("can_construct", Tooltipped::Yes, district_sc);
        vd.field_bool("show_disabled");
    }
}

#[derive(Clone, Debug)]
pub struct Rite {}

inventory::submit! {
    ItemLoader::Normal(GameFlags::Ck3, Item::Rite, Rite::add)
}

impl Rite {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::Rite, key, block, Box::new(Self {}));
    }
}

impl DbKind for Rite {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        let mut sc = ScopeContext::new(Scopes::Rite, key);

        if !vd.field_validated_sc("name", &mut sc, validate_desc) {
            data.verify_exists(Item::Localization, key);
        }
        if !vd.field_validated_sc("desc", &mut sc, validate_desc) {
            let loca = format!("{key}_desc");
            data.verify_exists_implied(Item::Localization, &loca, key);
        }
        vd.field_value("icon"); // TODO: check DYNAMIC_RITE_ICON_PATH
        vd.field_validated("color", validate_possibly_named_color);
        vd.field_item("founder", Item::Title);
        vd.field_item("faith", Item::Faith);
        vd.field_list_items("cultures", Item::Culture);
        vd.field_bool("convert");
        vd.field_bool("create");
        vd.field_bool("history");
        vd.field_list_items("tenets", Item::Tenet);
        vd.field_list_items("doctrines", Item::Doctrine);
        vd.multi_field_validated_block("tenet_selection_pair", validate_tenet_selection_pair);
        vd.field_validated_block("localization", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.unknown_value_fields(|_, token| data.verify_exists(Item::Localization, token));
        });
    }
}

#[derive(Clone, Debug)]
pub struct Tenet {}

inventory::submit! {
    ItemLoader::Normal(GameFlags::Ck3, Item::Tenet, Tenet::add)
}

impl Tenet {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::Tenet, key, block, Box::new(Self {}));
    }
}

impl DbKind for Tenet {
    fn add_subitems(&self, _key: &Token, block: &Block, db: &mut Db) {
        // Tenet parameters are checked with `has_doctrine_parameter` like doctrine parameters.
        if let Some(block) = block.get_field_block("parameters") {
            for (key, value) in block.iter_assignments() {
                if value.is("yes") || value.is("no") {
                    db.add_flag(Item::DoctrineBooleanParameter, key.clone());
                }
                db.add_flag(Item::DoctrineParameter, key.clone());
            }
            for token in block.iter_values() {
                db.add_flag(Item::DoctrineBooleanParameter, token.clone());
                db.add_flag(Item::DoctrineParameter, token.clone());
            }
        }
        if let Some(block) = block.get_field_block("special_parameters") {
            for (key, _) in block.iter_assignments() {
                db.add_flag(Item::DoctrineParameter, key.clone());
            }
        }
        if let Some(block) = block.get_field_block("personal_tenet_parameters") {
            for token in block.iter_values() {
                db.add_flag(Item::PersonalTenetFlag, token.clone());
            }
            for (key, _) in block.iter_assignments() {
                db.add_flag(Item::PersonalTenetFlag, key.clone());
            }
        }
    }

    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        let mut sc = ScopeContext::new(Scopes::Rite, key);
        let mut faith_sc = ScopeContext::new(Scopes::Faith, key);
        faith_sc.define_list("selected_doctrines", Scopes::Doctrine | Scopes::Tenet, key);
        faith_sc.define_name("actor", Scopes::Character, key);

        // TODO: triggered icons; default is the key in TENET_TYPE_ICON_PATH
        vd.multi_field_block("icon");
        if !vd.field_validated_sc("name", &mut sc, validate_desc) {
            let loca = format!("{key}_name");
            data.verify_exists_implied(Item::Localization, &loca, key);
        }
        if !vd.field_validated_sc("desc", &mut sc, validate_desc) {
            let loca = format!("{key}_desc");
            data.verify_exists_implied(Item::Localization, &loca, key);
        }
        vd.field_validated_sc("historical_glossary", &mut sc, validate_desc);
        vd.field_bool("visible");
        vd.field_item("requires_dlc_flag", Item::DlcFeature);
        vd.field_block("parameters"); // registered in add_subitems
        vd.field_script_value("piety_cost", &mut sc);
        vd.field_trigger("is_shown", Tooltipped::No, &mut faith_sc);
        vd.field_trigger("can_pick", Tooltipped::Yes, &mut faith_sc);
        vd.field_trigger_rooted("can_pick_as_personal_tenet", Tooltipped::Yes, Scopes::Character);
        vd.field_numeric("divergence_multiplier");
        for (field, kinds) in [
            ("character_modifier", ModifKinds::Character),
            ("clergy_modifier", ModifKinds::Character),
            ("personal_tenet_modifier", ModifKinds::Character),
            ("county_modifier", ModifKinds::County),
        ] {
            vd.field_validated_block(field, |block, data| {
                let mut vd = Validator::new(block, data);
                vd.field_item("name", Item::Localization);
                validate_modifs(block, data, kinds, vd);
            });
        }
        vd.field_validated_block("traits", validate_traits);
        vd.field_block("special_parameters"); // TODO
        vd.field_list("personal_tenet_parameters"); // registered in add_subitems
    }
}

#[derive(Clone, Debug)]
pub struct RiteIcon {}

inventory::submit! {
    ItemLoader::Normal(GameFlags::Ck3, Item::RiteIcon, RiteIcon::add)
}

impl RiteIcon {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::RiteIcon, key, block, Box::new(Self {}));
    }
}

fn rite_creation_sc(key: &Token) -> ScopeContext {
    let mut sc = ScopeContext::new(Scopes::Rite, key);
    sc.define_name("founder", Scopes::Character, key);
    sc.define_name("faith", Scopes::Faith, key);
    sc
}

impl DbKind for RiteIcon {
    fn validate(&self, _key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        vd.field_list("custom_faith_icons"); // TODO: check DYNAMIC_RITE_ICON_PATH
        vd.field_trigger_builder("trigger", Tooltipped::No, rite_creation_sc);
    }
}

#[derive(Clone, Debug)]
pub struct RiteName {}

inventory::submit! {
    ItemLoader::Normal(GameFlags::Ck3, Item::RiteName, RiteName::add)
}

impl RiteName {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::RiteName, key, block, Box::new(Self {}));
    }
}

impl DbKind for RiteName {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        let name = vd.field_value("name").unwrap_or(key);
        data.verify_exists(Item::Localization, name);
        vd.field_trigger_builder("trigger", Tooltipped::No, rite_creation_sc);
    }
}

#[derive(Clone, Debug)]
pub struct DoctrineCategory {}

inventory::submit! {
    ItemLoader::Normal(GameFlags::Ck3, Item::DoctrineCategory, DoctrineCategory::add)
}

impl DoctrineCategory {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::DoctrineCategory, key, block, Box::new(Self {}));
    }
}

impl DbKind for DoctrineCategory {
    fn validate(&self, _key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        vd.field_integer("sort_order");
        vd.field_list("gui_tags");
        vd.field_bool("visible");
    }
}
