//! Multi-hop routes from a static corridor graph, and warehouse ID to city resolution.

const DEFAULT_CITY: &str = "Chicago";

fn neighbors(city: &str) -> &'static [&'static str] {
    match city {
        "Chicago" => &["Indianapolis", "Milwaukee", "St. Louis"],
        "Indianapolis" => &["Louisville", "Columbus", "Cincinnati"],
        "Louisville" => &["Nashville", "Lexington", "Cincinnati"],
        "Nashville" => &["Atlanta", "Memphis", "Knoxville"],
        "Atlanta" => &["Charlotte", "Birmingham", "Savannah"],
        "Memphis" => &["Little Rock", "Jackson", "Nashville"],
        "Dallas" => &["Oklahoma City", "Austin", "Houston"],
        "Houston" => &["San Antonio", "Baton Rouge", "Austin"],
        "Denver" => &["Albuquerque", "Colorado Springs", "Salt Lake City"],
        "Salt Lake City" => &["Las Vegas", "Boise", "Denver"],
        "Los Angeles" => &["San Diego", "Las Vegas", "Phoenix"],
        "Seattle" => &["Portland", "Boise", "Spokane"],
        "New York" => &["Philadelphia", "Boston", "Newark"],
        "Philadelphia" => &["Baltimore", "New York", "Pittsburgh"],
        "Pittsburgh" => &["Cleveland", "Columbus", "Philadelphia"],
        "Columbus" => &["Indianapolis", "Cleveland", "Pittsburgh"],
        "Cleveland" => &["Pittsburgh", "Detroit", "Columbus"],
        "Detroit" => &["Cleveland", "Chicago", "Toledo"],
        "Milwaukee" => &["Chicago", "Madison", "Green Bay"],
        "St. Louis" => &["Kansas City", "Memphis", "Chicago"],
        "Kansas City" => &["St. Louis", "Omaha", "Wichita"],
        _ => &[],
    }
}

/// Warehouse/store UUID prefixes to city.
fn catalog(prefix: &str) -> Option<&'static str> {
    Some(match prefix {
        "d5566b" => "Chicago",
        "c42f0d" => "Dallas",
        "b145f3" => "Atlanta",
        "f43722" => "Los Angeles",
        "50d337" => "Nashville",
        "172eb8" => "Houston",
        "65e454" => "Denver",
        "745bee" => "Philadelphia",
        _ => return None,
    })
}

/// `None` only for an ID made of separators, which Java rejects by throwing.
pub fn resolve_city(location_id: Option<&str>) -> Option<String> {
    let Some(id) = location_id.filter(|id| !id.trim().is_empty()) else {
        return Some(DEFAULT_CITY.into());
    };
    if !neighbors(id).is_empty() {
        return Some(id.into());
    }
    if id.chars().count() < 6 {
        return Some(DEFAULT_CITY.into());
    }
    let prefix: String = id.chars().take(6).collect::<String>().to_lowercase();
    if let Some(city) = catalog(&prefix) {
        return Some(city.into());
    }
    let spaced = id.replace('-', " ");
    let mut letters = spaced.trim().split(' ').next()?.chars();
    let first = letters.next()?;
    Some(first.to_uppercase().collect::<String>() + &letters.as_str().to_lowercase())
}

pub fn build_initial_route(
    origin_id: Option<&str>,
    destination_id: Option<&str>,
) -> Option<String> {
    let origin = resolve_city(origin_id)?;
    let destination = resolve_city(destination_id)?;
    let path =
        find_path(&origin, &destination, &[], 8).unwrap_or_else(|| vec![origin, destination]);
    Some(path.join(","))
}

/// Alternative routes, each using a different first hop from the origin.
pub fn build_alternatives(current_route: &str) -> Vec<Vec<String>> {
    let waypoints: Vec<&str> = current_route.split(',').collect();
    if waypoints.len() < 2 {
        return Vec::new();
    }
    let origin = waypoints[0].trim();
    let destination = waypoints[waypoints.len() - 1].trim();

    neighbors(origin)
        .iter()
        .filter(|via| **via != waypoints[1].trim())
        .map(|via| {
            let mut path = vec![origin.to_string(), via.to_string()];
            // The remainder repeats earlier cities; kept as is to match the Java output.
            match find_path(via, destination, &path, 6) {
                Some(remainder) => path.extend(remainder.into_iter().skip(1)),
                None => path.push(destination.to_string()),
            }
            path
        })
        .collect()
}

/// Depth-first search; `None` means unreachable within depth.
fn find_path(
    current: &str,
    destination: &str,
    visited: &[String],
    depth: u32,
) -> Option<Vec<String>> {
    if current == destination {
        return Some([visited, &[destination.to_string()]].concat());
    }
    if depth == 0 {
        return None;
    }
    neighbors(current)
        .iter()
        .filter(|next| !visited.iter().any(|city| city == *next))
        .find_map(|next| {
            let extended = [visited, &[current.to_string()]].concat();
            find_path(next, destination, &extended, depth - 1)
        })
}
