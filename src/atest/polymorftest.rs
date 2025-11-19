// pub trait Animal {
//     fn speak(&self);
// }
//
// pub struct Macan;
// pub struct Cat;
//
// impl Animal for Macan {
//     fn speak(&self) {
//         println!("Woof!");
//     }
// }
//
// impl Animal for Cat {
//     fn speak(&self) {
//         println!("Meow!");
//     }
// }
//
// pub fn make_speak(animal: &dyn Animal) {
//     animal.speak();
// }