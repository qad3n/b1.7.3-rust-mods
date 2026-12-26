#![no_std]

use serde::{Deserialize, Serialize};

pub const SERVICE: &str = "wirelessredstone:ether";
pub const LOOKUP: &str = "wirelessredstone:node";
pub const VERSION: u32 = 1;
pub const FREQUENCIES: i32 = 10000;

pub mod methods
{
    // service with Query in and bool out
    pub const STATE: &str = "state";
    // service with dimension in and Vec<u16> out
    pub const ACTIVE: &str = "active";
    // service with Near in and optional transmitter out
    pub const CLOSEST: &str = "closest";
    // lookup with the i32 frequency out
    pub const FREQUENCY: &str = "frequency";
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Query
{
    pub world: i32,
    pub freq: i32,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Near
{
    pub world: i32,
    pub x: i32,
    pub z: i32,
    pub freq: i32,
}
