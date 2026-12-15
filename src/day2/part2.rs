fn main() {
    let input = "vvbbyobvroovbrvbyvrbbovobrybvbrvoyorrvbrvroybyoyyvyvrooyoyrobrrrboyvorybybyvbobyoyyvboybbrrobvboyorrovyyobrybovbovrvbvbvvbboyrbvyrbvvoybybvbrobyvvrvovooyyboovybbvyrbovrvyvvbvvvvbrboborvrbbvvbybovoryoboobyvvyvbvryyoooorbovbovorbrbrybrovbrbbyvrbbvbbyvboororrbobbyororryrovbobbovobyroybryvvybbbrybvobyvoyyrrbrvbroovryoybroybvybbbbryvoborbvbboovboovrrvvbbyorbboyvroorobyobyovyrboboyvbvyrvroyyvyvvovrvvvbbvbbbbvbobvvrbroyooryobvoyvyovroyybvyyyoovvborbobyrorrbrryvyyyvovvvyvbbyrrvoybobyrobobbobvyovvryvvbbobrrbrbyybooorbboybbrryvvrbbbovyyvvbboobbrvrvobvyvvvrvbrrvvyobyvvrbboyoobobyvyybvoyoobrbvbrrvrbrvbyyyyvrrbyovovvbobyoobvoyrryrryorvrvvbboboyyvobrvybvovovbryyyoobrvrybbryrrbrorvvrvoorbboyooyrvboyooooyoyrorboybbbbbbyvvrrrovbyybvryoryovvvrbbbbrbrryooryryobvbvvvybbbbrrrrbbooobrbyobybbboyoryrvobryboyvbryorrbryoyrrvoyyvbvoyvbvyoyvrbooorvbryoooorvrobobbbrybyvyovvoyyyvoboybyorrooyyvvvobyoybovvborrvyvvbbyvybryooobyvyobbyrbv";
    
    let roygbv = ['r', 'o', 'y', 'g', 'b', 'v'];
    let weights = [1, 6, 5, 4, 3, 2];
    let mut dist = 0;

    let mut sorted_input = input.chars().collect::<Vec<char>>();
    sorted_input.sort_by(|a, b| {
        let a_index = roygbv.iter().position(|&c| c == *a).unwrap();
        let b_index = roygbv.iter().position(|&c| c == *b).unwrap();
        weights[a_index].cmp(&weights[b_index])
    });

    // print!("Sorted input: {}", sorted_input.iter().collect::<String>());

    for c in sorted_input {
        loop {
            dist += 1;
            if roygbv[dist % 6] == c {
                break;
            }
        }
    }

    print!("{}", dist);
}
