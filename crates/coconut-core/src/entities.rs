
#[derive(Hash)]
pub struct Entity {
    id:EntityID
}
/// A raw id for a entity
#[derive(Debug,Hash,PartialEq, Eq)]
pub struct EntityID(u32);