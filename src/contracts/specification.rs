use crate::models::value_objects::{EntityId, Name};

pub struct ProductSpecification {
    pub id: Option<EntityId>,
    pub name: Option<Name>,
}

impl ProductSpecification {
    pub fn new() -> Self {
        Self {
            id: None,
            name: None,
        }
    }

    pub fn with_id(mut self, id: EntityId) -> Self {
        self.id = Some(id);
        self
    }

    pub fn with_name(mut self, name: Name) -> Self {
        self.name = Some(name);
        self
    }
}

pub struct DishSpecification {
    pub id: Option<EntityId>,
    pub name: Option<Name>,
}

impl DishSpecification {
    pub fn new() -> Self {
        Self {
            id: None,
            name: None,
        }
    }

    pub fn with_id(mut self, id: EntityId) -> Self {
        self.id = Some(id);
        self
    }

    pub fn with_name(mut self, name: Name) -> Self {
        self.name = Some(name);
        self
    }
}

pub struct RecipeSpecification {
    pub id: Option<EntityId>,
    pub dish_id: Option<EntityId>,
}

impl RecipeSpecification {
    pub fn new() -> Self {
        Self {
            id: None,
            dish_id: None,
        }
    }

    pub fn with_id(mut self, id: EntityId) -> Self {
        self.id = Some(id);
        self
    }

    pub fn with_dish_id(mut self, dish_id: EntityId) -> Self {
        self.dish_id = Some(dish_id);
        self
    }
}

pub struct CookingSpecification {
    pub id: Option<EntityId>,
    pub dish_id: Option<EntityId>,
}

impl CookingSpecification {
    pub fn new() -> Self {
        Self {
            id: None,
            dish_id: None,
        }
    }

    pub fn with_id(mut self, id: EntityId) -> Self {
        self.id = Some(id);
        self
    }

    pub fn with_dish_id(mut self, dish_id: EntityId) -> Self {
        self.dish_id = Some(dish_id);
        self
    }
}