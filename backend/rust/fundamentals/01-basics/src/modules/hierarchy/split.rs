pub fn collect_across_files() -> [&'static str; 6] {
    let indirect = super::my::indirect_access();

    [
        "split",
        super::my::function(),
        indirect[0],
        indirect[1],
        super::my::nested::function(),
        super::my::nested::indirect_inaccessible_access(),
    ]
}
