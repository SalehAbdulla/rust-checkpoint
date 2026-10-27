pub fn count_factorial_steps(factorial: u64) -> u64 {
    

    if factorial == 0 || factorial == 1 {
        return 0;
    }


    let (mut steps, mut product) = (1u64, 1u64);

    while product < factorial {
        steps += 1;
        product *= steps;
    }

    if product == factorial {steps} else {0}

}