
use crate::ui::inventory::inventory_logic::Inventory;
use crate::items::Item;
use crate::load;


#[derive(Debug, Clone, Eq, PartialEq, Hash,)]
pub struct ShopRequirements {
    item: Item,
    purchase_price: u32,
    sale_price: u32,
}

impl Default for ShopRequirements {
    fn default() -> ShopRequirements {
        ShopRequirements {
            item: Item::empty_item(),
            purchase_price: 0,
            sale_price: 0,
        }
    }
}

impl ShopRequirements {
    
    pub fn get_item(&self) -> Item {
        self.item.clone()
    }
    pub fn get_purchase_price(&self) -> u32 {
        self.purchase_price.clone()
    }
    pub fn get_sale_price(&self) -> u32 {
        self.sale_price.clone()
    }
}


pub fn get_shop_requirements(item_name: &str) -> ShopRequirements {
    
    match item_name {
        
        // Crystals
        "Amethyst" => ShopRequirements { purchase_price: 3, sale_price: 1, item: load::load_item("../../assets/resources/crystals/amethyst.json") },
        "Tigers Eye" => ShopRequirements { purchase_price: 3, sale_price: 1, item: load::load_item("../../assets/resources/crystals/tigers-eye.json") },
        "Jasper" => ShopRequirements { purchase_price: 9, sale_price: 3, item: load::load_item("../../assets/resources/crystals/jasper.json") },
        "Sapphire" => ShopRequirements { purchase_price: 9, sale_price: 3, item: load::load_item("../../assets/resources/crystals/sapphire.json") },
        "Lapis Lazuli" => ShopRequirements { purchase_price: 27, sale_price: 9, item: load::load_item("../../assets/resources/crystals/lapis-lazuli.json") },
        "Quartz" => ShopRequirements { purchase_price: 81, sale_price: 27, item: load::load_item("../../assets/resources/crystals/quartz.json") },
        "Obsidian" => ShopRequirements { purchase_price: 243, sale_price: 81, item: load::load_item("../../assets/resources/crystals/obsidian.json") },
        "Peridot" => ShopRequirements { purchase_price: 729, sale_price: 243, item: load::load_item("../../assets/resources/crystals/peridot.json") },

        // Materials
        "Cloth" => ShopRequirements { purchase_price: 3, sale_price: 1, item: load::load_item("../../assets/resources/materials/cloth.json") },
        "Wood" => ShopRequirements { purchase_price: 3, sale_price: 1, item: load::load_item("../../assets/resources/materials/wood.json") },
        "Silk" => ShopRequirements { purchase_price: 9, sale_price: 3, item: load::load_item("../../assets/resources/materials/silk.json") },
        "Leather" => ShopRequirements { purchase_price: 9, sale_price: 3, item: load::load_item("../../assets/resources/materials/leather.json") },
        "Bronze" => ShopRequirements { purchase_price: 27, sale_price: 9, item: load::load_item("../../assets/resources/materials/bronze.json") },
        "Iron" => ShopRequirements { purchase_price: 81, sale_price: 27, item: load::load_item("../../assets/resources/materials/iron.json") },
        "Gold" => ShopRequirements { purchase_price: 243, sale_price: 81, item: load::load_item("../../assets/resources/materials/gold.json") },
        "Dragonscale" => ShopRequirements { purchase_price: 729, sale_price: 243, item: load::load_item("../../assets/resources/materials/dragonscale.json") },

        // Reagents
        "Bayleaf" => ShopRequirements { purchase_price: 3, sale_price: 1, item: load::load_item("../../assets/resources/reagents/bayleaf.json") },
        "Chickweed" => ShopRequirements { purchase_price: 3, sale_price: 1, item: load::load_item("../../assets/resources/reagents/chickweed.json") },
        "Mugwort" => ShopRequirements { purchase_price: 3, sale_price: 1, item: load::load_item("../../assets/resources/reagents/mugwort.json") },
        "Sage" => ShopRequirements { purchase_price: 3, sale_price: 1, item: load::load_item("../../assets/resources/reagents/sage.json") },
        "Senna" => ShopRequirements { purchase_price: 3, sale_price: 1, item: load::load_item("../../assets/resources/reagents/senna.json") },
        "Thistle" => ShopRequirements { purchase_price: 3, sale_price: 1, item: load::load_item("../../assets/resources/reagents/thistle.json") },
        "Willow" => ShopRequirements { purchase_price: 3, sale_price: 1, item: load::load_item("../../assets/resources/reagents/willow.json") },
        "Yarrow" => ShopRequirements { purchase_price: 3, sale_price: 1, item: load::load_item("../../assets/resources/reagents/yarrow.json") },

        // Souls
        "Aquatic Soul" => ShopRequirements { purchase_price: 3, sale_price: 1, item: load::load_item("../../assets/resources/souls/aquatic.json") },
        "Beast Soul" => ShopRequirements { purchase_price: 3, sale_price: 1, item: load::load_item("../../assets/resources/souls/beast.json") },
        "Dark Soul" => ShopRequirements { purchase_price: 9, sale_price: 3, item: load::load_item("../../assets/resources/souls/dark.json") },
        "Demon Soul" => ShopRequirements { purchase_price: 9, sale_price: 3, item: load::load_item("../../assets/resources/souls/demon.json") },
        "Dragon Soul" => ShopRequirements { purchase_price: 27, sale_price: 9, item: load::load_item("../../assets/resources/souls/dragon.json") },
        "Elemental Soul" => ShopRequirements { purchase_price: 81, sale_price: 27, item: load::load_item("../../assets/resources/souls/elemental.json") },
        "Humanoid Soul" => ShopRequirements { purchase_price: 243, sale_price: 81, item: load::load_item("../../assets/resources/souls/humanoid.json") },
        "Undead Soul" => ShopRequirements { purchase_price: 729, sale_price: 243, item: load::load_item("../../assets/resources/souls/undead.json") },

        _ => ShopRequirements::default()
    }
}


pub fn sell_resource(quantity: u32, requirements: ShopRequirements) {

    let mut inventory: Inventory = load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Inventory.json");
    
    let cost = requirements.get_sale_price() * quantity;

    let resource_in_stock = inventory.get_quantity_of_resource_in_stock(requirements.get_item().name.as_str());
    println!("resource_in_stock | {}", resource_in_stock);
    println!("quantity | {}", quantity);
    if resource_in_stock >= quantity {
        
        inventory.subtract_resources(requirements.get_item().name.as_str(), quantity);
        inventory.add_coins(cost);
        inventory.save_inventory();
    } else {
        println!("Purchase failed due to lack of resources in stock")
    }
}

pub fn buy_resource(quantity: u32, requirements: ShopRequirements) {
    
    let mut inventory: Inventory = load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Inventory.json");
    
    let cost = requirements.get_purchase_price() * quantity;

    if inventory.check_sufficient_coins(cost) {
        
        inventory.subtract_coins(cost);
        inventory.add_resources(requirements.get_item().name.as_str(), quantity);
        inventory.save_inventory();
    } else {
        println!("Purchase failed due to lack of funds")
    }
}