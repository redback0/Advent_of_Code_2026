use std::{
    cell::{OnceCell, RefCell},
    collections::{BTreeMap, HashMap, HashSet},
    io::BufRead,
    rc::Rc,
};

#[derive(Debug, Clone)]
struct Coordinate {
    x: i32,
    y: i32,
}

impl Coordinate {
    fn from(s: &str) -> Self {
        let mut v = s.split(',').map(|v| v.parse::<i32>().unwrap());
        Self {
            x: v.next().unwrap(),
            y: v.next().unwrap(),
        }
    }

    fn between(&self, other: &Self) -> Self {
        let diff = other.sub(self);
        self.add(&diff.div(2))
    }

    fn add(&self, other: &Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }

    fn sub(&self, other: &Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }

    fn div(&self, divider: i32) -> Self {
        Self {
            x: self.x / divider,
            y: self.y / divider,
        }
    }

    fn invert(&self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}

#[derive(Debug)]
struct Location {
    name: String,
    real: OnceCell<Coordinate>,
    between: Vec<(String, String)>,
    relative: RefCell<HashMap<String, Coordinate>>,
    mentioned_by: HashSet<String>,
}

impl Location {
    fn new(name: &str) -> Self {
        Self {
            name: String::from(name),
            real: OnceCell::new(),
            between: vec![],
            relative: RefCell::new(HashMap::new()),
            mentioned_by: HashSet::new(),
        }
    }

    fn fill_relatives(
        &self,
        name: &String,
        offset: Coordinate,
        locations: &mut BTreeMap<String, Rc<Location>>,
    ) {
        let other = locations.get(name).unwrap();
        for (loc_name, loc_offset) in other.relative.borrow().iter() {
            self.relative
                .borrow_mut()
                .insert(loc_name.clone(), loc_offset.sub(&offset));
            let loc = locations.get(loc_name).unwrap();
            let mut loc_rels = loc.relative.borrow_mut();
            let new_offset = loc_offset.sub(&offset).invert();
            loc_rels.insert(self.name.clone(), new_offset.clone());
            loc_rels.extend(
                self.relative
                    .borrow()
                    .iter()
                    .filter(|(n, _)| *n != loc_name)
                    .map(|v| (v.0.clone(), v.1.add(&new_offset))),
            );
        }
        for (loc_name, loc_offset) in self.relative.borrow().iter() {
            other
                .relative
                .borrow_mut()
                .insert(loc_name.clone(), loc_offset.add(&offset));
            let mut loc_rels = locations.get(loc_name).unwrap().relative.borrow_mut();
            let new_offset = loc_offset.add(&offset).invert();
            loc_rels.insert(other.name.clone(), new_offset.clone());
            loc_rels.extend(
                other
                    .relative
                    .borrow()
                    .iter()
                    .filter(|(n, _)| *n != loc_name)
                    .map(|v| (v.0.clone(), v.1.add(&new_offset))),
            );
        }
        self.relative
            .borrow_mut()
            .insert(other.name.clone(), offset.invert());
        other
            .relative
            .borrow_mut()
            .insert(self.name.clone(), offset);
    }

    fn betweens_with(&self, name: &String) -> HashSet<String> {
        let mut others = HashSet::new();
        for between in &self.between {
            if &between.0 == name {
                others.insert(between.1.clone());
            } else if &between.1 == name {
                others.insert(between.0.clone());
            }
        }
        others
    }

    fn get_coords(
        &self,
        locations: &BTreeMap<String, Rc<Location>>,
        stack: &mut Vec<String>,
    ) -> Option<&Coordinate> {
        if self.real.get().is_some() {
            return self.real.get();
        }
        stack.push(self.name.clone());
        for loc_names in &self.between {
            let in_stack1 = stack.contains(&loc_names.0);
            let in_stack2 = stack.contains(&loc_names.1);

            if !in_stack1 {
                let loc1_coords_opt = locations
                    .get(&loc_names.0)
                    .unwrap()
                    .get_coords(locations, stack);
                let loc2 = locations.get(&loc_names.1).unwrap();
                if loc1_coords_opt.is_some() {
                    for far_loc_name in &loc2.betweens_with(&self.name) {
                        if stack.contains(far_loc_name) {
                            continue;
                        }
                        let far_loc_coords_opt = locations
                            .get(far_loc_name)
                            .unwrap()
                            .get_coords(locations, stack);
                        if far_loc_coords_opt.is_none() {
                            continue;
                        }
                        let loc1_coords = loc1_coords_opt.unwrap();
                        let diff = far_loc_coords_opt.unwrap().sub(loc1_coords);
                        self.real.set(loc1_coords.add(&diff.div(3))).unwrap();
                        stack.pop();
                        return self.real.get();
                    }
                }
            }
            if !in_stack2 {
                let loc2_coords_opt = locations
                    .get(&loc_names.1)
                    .unwrap()
                    .get_coords(locations, stack);
                let loc1 = locations.get(&loc_names.0).unwrap();
                if loc2_coords_opt.is_some() {
                    for far_loc_name in &loc1.betweens_with(&self.name) {
                        if stack.contains(far_loc_name) {
                            continue;
                        }
                        let far_loc_coords_opt = locations
                            .get(far_loc_name)
                            .unwrap()
                            .get_coords(locations, stack);
                        if far_loc_coords_opt.is_none() {
                            continue;
                        }
                        let loc2_coords = loc2_coords_opt.unwrap();
                        let diff = far_loc_coords_opt.unwrap().sub(loc2_coords);
                        self.real.set(loc2_coords.add(&diff.div(3))).unwrap();
                        stack.pop();
                        return self.real.get();
                    }
                }
            }

            if in_stack1 || in_stack2 {
                continue;
            }
            let loc1_coords_opt = locations
                .get(&loc_names.0)
                .unwrap()
                .get_coords(locations, stack);
            let loc2_coords_opt = locations
                .get(&loc_names.1)
                .unwrap()
                .get_coords(locations, stack);
            if loc1_coords_opt.is_some() && loc2_coords_opt.is_some() {
                self.real
                    .set(loc1_coords_opt.unwrap().between(loc2_coords_opt.unwrap()))
                    .unwrap();
                stack.pop();
                return self.real.get();
            }
        }
        for (loc_name, offset) in self.relative.borrow().iter() {
            if stack.contains(loc_name) {
                continue;
            }
            let loc_coords = locations
                .get(loc_name)
                .unwrap()
                .get_coords(locations, stack);
            if loc_coords.is_some() {
                self.real.set(loc_coords.unwrap().add(offset)).unwrap();
                stack.pop();
                return self.real.get();
            }
        }
        for loc_name in &self.mentioned_by {
            if stack.contains(loc_name) {
                continue;
            }
            let loc = locations.get(loc_name).unwrap();
            let coords_opt = loc.get_coords_for(&self.name, locations, stack);
            if coords_opt.is_some() {
                self.real.set(coords_opt.unwrap()).unwrap();
                stack.pop();
                return self.real.get();
            }
        }
        stack.pop();
        self.real.get()
    }

    fn get_coords_for(
        &self,
        name: &String,
        locations: &BTreeMap<String, Rc<Location>>,
        stack: &mut Vec<String>,
    ) -> Option<Coordinate> {
        stack.push(self.name.clone());
        for loc_names in &self.between {
            for loc_names2 in &self.between {
                if loc_names == loc_names2 {
                    continue;
                }
                let mut all_loc_names = [&loc_names.0, &loc_names.1, &loc_names2.0, &loc_names2.1];
                if !all_loc_names.contains(&name) {
                    continue;
                }
                all_loc_names.sort();
                let pin = match all_loc_names.windows(2).find(|v| v[0] == v[1]) {
                    Some(v) => v[0],
                    None => continue,
                };
                if pin == name {
                    continue;
                }
                let eq = *all_loc_names
                    .iter()
                    .find(|&v| v != &name && v != &pin)
                    .unwrap();
                if stack.contains(eq) {
                    continue;
                }
                let eq_coords = locations.get(eq).unwrap().get_coords(locations, stack);
                if eq_coords.is_some() {
                    stack.pop();
                    return Some(eq_coords.unwrap().clone());
                }
            }
        }
        let self_coord = match self.get_coords(locations, stack) {
            Some(v) => v,
            None => return None,
        };
        for loc_names in &self.between {
            if !stack.contains(&loc_names.1) && &loc_names.0 == name {
                let loc = locations.get(&loc_names.1).unwrap();
                let loc_coord = loc.get_coords(locations, stack);
                if loc_coord.is_some() {
                    let diff = self_coord.sub(loc_coord.unwrap());
                    stack.pop();
                    return Some(self_coord.add(&diff.div(2)));
                }
            } else if !stack.contains(&loc_names.0) && &loc_names.1 == name {
                let loc = locations.get(&loc_names.0).unwrap();
                let loc_coord = loc.get_coords(locations, stack);
                if loc_coord.is_some() {
                    let diff = self_coord.sub(loc_coord.unwrap());
                    stack.pop();
                    return Some(self_coord.add(&diff.div(2)));
                }
            }
        }
        for (loc, offset) in self.relative.borrow().iter() {
            if loc == name {
                stack.pop();
                return Some(self_coord.sub(offset));
            }
        }
        stack.pop();
        None
    }
}

fn locations_get_set(
    locations: &mut BTreeMap<String, Rc<Location>>,
    name: &String,
) -> Rc<Location> {
    if !locations.contains_key(name) {
        locations.insert(name.clone(), Rc::new(Location::new(name)));
    }
    locations.get(name).unwrap().clone()
}

fn locations_get_set_mut<'a>(
    locations: &'a mut BTreeMap<String, Rc<Location>>,
    name: &String,
) -> Option<&'a mut Location> {
    if !locations.contains_key(name) {
        locations.insert(name.clone(), Rc::new(Location::new(name)));
    }
    Rc::get_mut(locations.get_mut(name).unwrap())
}

fn main() {
    let input = std::fs::File::open("input").unwrap();
    let mut locations = BTreeMap::new();

    for line_res in std::io::BufReader::new(input).lines() {
        let line = line_res.unwrap();
        let mut args = line.split(' ');
        let name = String::from(args.next().unwrap());

        let loc = locations_get_set(&mut locations, &name);

        args.next();

        match args.next().unwrap() {
            "at" => _ = loc.real.set(Coordinate::from(args.next().unwrap())),
            "between" => {
                let bet1 = String::from(args.next().unwrap());
                let bet2 = String::from(args.nth(1).unwrap());
                locations_get_set_mut(&mut locations, &bet1)
                    .unwrap()
                    .mentioned_by
                    .insert(name.clone());
                locations_get_set_mut(&mut locations, &bet2)
                    .unwrap()
                    .mentioned_by
                    .insert(name.clone());
                drop(loc);
                let loc = locations_get_set_mut(&mut locations, &name).unwrap();
                _ = loc.between.push((bet1, bet2))
            }
            rel => {
                let from = String::from(args.nth(1).unwrap());
                let offset = Coordinate::from(rel);
                locations_get_set(&mut locations, &from).fill_relatives(
                    &name,
                    offset.clone(),
                    &mut locations,
                );
            }
        }
    }

    let shovel = locations.get("SHOVEL").unwrap();
    let shovel_coords = shovel.get_coords(&locations, &mut vec![]);

    let x = locations.get("X").unwrap();
    let x_coords = x.get_coords(&locations, &mut vec![]);

    let unset = locations
        .iter()
        .filter(|(_, loc)| loc.real.get().is_none())
        .map(|v| v)
        .count();

    locations.iter().for_each(|(_, loc)| {
        if loc.real.get().is_some() {
            return;
        }
        let mut usefuls = vec![];
        for bet in &loc.between {
            if locations.get(&bet.0).unwrap().real.get().is_some() {
                usefuls.push(&bet.0);
            } else if locations.get(&bet.1).unwrap().real.get().is_some() {
                usefuls.push(&bet.1);
            }
        }
        for men in &loc.mentioned_by {
            if locations.get(men).unwrap().real.get().is_some() {
                usefuls.push(men);
            }
        }
        if usefuls.len() > 0 {
            for useful in usefuls {
                println!("useful neighbor: {}", useful);
            }
            println!("POTENTIAL CANDIDATE: {:#?}", loc);
        }
    });

    println!("SHOVEL: {:#?}", shovel_coords);
    println!("X: {:#?}", x_coords);
    println!("locations unset: {}", unset);
}
