// // implementation
// pub trait Animal {
//     fn bio(&self);
//     fn running(&self) {
//         print!("Animal Can Run")
//     }
// }
//
// pub struct Action {
//     pub name: String,
// }
//
// pub struct Dog {
//     pub name: String,
//     pub action: Action
// }
//
//
// impl Animal for Dog {
//     fn bio(&self) {
//         println!("name of dog {}", self.name)
//     }
//
//     fn running(&self) {
//         println!("dog cant running {}",  self.action.name)
//     }
// }
//
// impl Dog {
//     pub fn new(name: &str, action_name: &str) -> Self {
//         Self {
//             name: name.to_string(),
//             action: Action {
//                 name: action_name.to_string(),
//             },
//         }
//     }
// }
//
//
//
//
// pub struct Select;
//
//
// pub trait Check {
//     fn check_umur(&self, umur: u8) -> bool;
// }
//
// impl Check for Select {
//     fn check_umur(&self, umur: u8) -> bool{
//         umur < 10
//     }
// }
//
//
//
