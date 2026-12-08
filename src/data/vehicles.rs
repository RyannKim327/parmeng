use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VehicleKind {
    Pickup,
    DeliveryTruck,
}

impl VehicleKind {
    pub const fn index(self) -> usize {
        match self {
            VehicleKind::Pickup => 0,
            VehicleKind::DeliveryTruck => 1,
        }
    }

    pub const fn def(self) -> &'static VehicleDef {
        &VEHICLES[self.index()]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct VehicleDef {
    pub kind: VehicleKind,
    pub name: &'static str,
    pub capacity: u32,
    pub speed: f32,
    pub price: u32,
    pub body: (u8, u8, u8),
    pub accent: (u8, u8, u8),
}

pub const VEHICLES: [VehicleDef; 2] = [
    VehicleDef {
        kind: VehicleKind::Pickup,
        name: "Farm Pickup",
        capacity: 20,
        speed: 225.0,
        price: 0,
        body: (178, 72, 58),
        accent: (86, 46, 40),
    },
    VehicleDef {
        kind: VehicleKind::DeliveryTruck,
        name: "Delivery Truck",
        capacity: 80,
        speed: 185.0,
        price: 1800,
        body: (72, 118, 160),
        accent: (44, 60, 78),
    },
];
