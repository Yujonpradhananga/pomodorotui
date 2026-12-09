trait Sellable {
    fn price(&self) -> u16;
    fn description(&self) -> String;
}

struct Sword {
    pub name: String,
    pub damage: u16,
    pub swing_time: u16,
}

struct Shield {
    pub name: String,
    pub block: u16,
    pub block_time: u16,
}

impl Sellable for Sword {
    fn price(&self) -> u16 {
        (self.damage) * (self.swing_time)
    }

    fn description(&self) -> String {
        format!("name is : {}", self.name)
    }
}

impl Sellable for Shield {
    fn price(&self) -> u16 {
        (self.block) * (self.block_time)
    }

    fn description(&self) -> String {
        format!("name is : {}", self.name)
    }
}

fn universal_sellable(item: &dyn Sellable) -> String {
    format!("{},{}", item.price(), item.description())
}

fn main() {
    let sword = Sword {
        name: "niga".into(),
        damage: 32,
        swing_time: 10,
    };

    let shield = Shield {
        name: "niga".into(),
        block: 100,
        block_time: 10,
    };

    let sellables: Vec<&dyn Sellable> = vec![&shield, &sword];

    for item in sellables {
        println!("{}", universal_sellable(item));
    }
}
