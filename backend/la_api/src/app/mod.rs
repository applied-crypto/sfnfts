//! The root module for "/" routes

// export all controllers
pub mod app_controller;

// export services
pub mod app_service;

// export the base route for this module
pub const BASE: &str = "/";

// export modules DTOs, structs, traits, etc.

// services that are used in the module but not exported
// mod service