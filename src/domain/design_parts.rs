//! A design's parts named and priced by the designer of its kind.

use crate::domain::{Catalogs, Design, DesignKind};

impl Catalogs {
    /// The name of a design's chassis, airframe or hull, if its designer has it.
    pub fn frame_name(&self, design: &Design) -> Option<&str> {
        match design.kind {
            DesignKind::Tank => self
                .tank_designer
                .chassis(&design.chassis)
                .map(|c| c.name.as_str()),
            DesignKind::Aircraft => self
                .aircraft_designer
                .airframe(&design.chassis)
                .map(|a| a.name.as_str()),
            DesignKind::Ship => self
                .ship_designer
                .hull(&design.chassis)
                .map(|h| h.name.as_str()),
        }
    }

    /// The name of a module of a design, if its designer has it.
    pub fn module_name(&self, design: &Design, module_id: &str) -> Option<&str> {
        match design.kind {
            DesignKind::Tank => self
                .tank_designer
                .module(module_id)
                .map(|m| m.name.as_str()),
            DesignKind::Aircraft => self
                .aircraft_designer
                .module(module_id)
                .map(|m| m.name.as_str()),
            DesignKind::Ship => self
                .ship_designer
                .module(module_id)
                .map(|m| m.name.as_str()),
        }
    }

    /// What a design costs to produce, by the designer of its kind.
    pub fn design_cost(&self, design: &Design) -> f64 {
        match design.kind {
            DesignKind::Tank => self.tank_designer.cost(design),
            DesignKind::Aircraft => self.aircraft_designer.cost(design),
            DesignKind::Ship => self.ship_designer.cost(design),
        }
    }

    /// The ids of a design's frame and modules its designer does not have.
    pub fn unknown_parts<'a>(&self, design: &'a Design) -> Vec<&'a String> {
        let frame = self.frame_name(design).is_none().then_some(&design.chassis);
        frame
            .into_iter()
            .chain(
                design
                    .modules
                    .values()
                    .filter(|id| self.module_name(design, id).is_none()),
            )
            .collect()
    }
}
