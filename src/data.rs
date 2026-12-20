use serde::{Deserialize, Serialize};

use crate::branch::Branch;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Branchlet {
	Value(Data),
	Branch(Branch),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Data {
	Int(i64),
	Point(f32), // TODO: I hate floats so make this a fixed point number.
	String(String),
}
