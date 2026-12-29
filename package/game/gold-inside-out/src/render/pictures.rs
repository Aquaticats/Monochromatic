// Written by bake. Do not edit.
//
// name, first layer, first slot, picture size, view kind (0 chase, 1 above, 2 half), columns, rows
pub const PICTURES: &[(&str, u32, u32, u32, u32, u32, u32)] = &[
    ("kestrel", 0, 0, 384, 0, 9, 7),
    ("tempest", 0, 63, 384, 0, 9, 7),
    ("cinder", 0, 126, 384, 0, 9, 7),
    ("anvil", 0, 189, 384, 0, 9, 7),
    ("longbow", 0, 252, 384, 0, 9, 7),
    ("scythe", 0, 315, 384, 0, 9, 7),
    ("broadside", 0, 378, 384, 0, 9, 7),
    ("falcon", 0, 441, 384, 0, 9, 7),
    ("wraith", 8, 0, 192, 2, 7, 13),
    ("scarab", 8, 91, 192, 2, 7, 13),
    ("crawler", 8, 182, 192, 2, 7, 13),
    ("cannon", 8, 273, 192, 2, 7, 13),
    ("gunboat", 8, 364, 192, 2, 7, 13),
    ("mine", 8, 455, 192, 1, 7, 7),
    ("crystal", 8, 504, 192, 1, 7, 7),
    ("rock", 8, 553, 192, 1, 6, 6),
    ("coin", 8, 589, 192, 1, 8, 8),
    ("prism", 8, 653, 192, 2, 7, 13),
    ("golem", 8, 744, 192, 2, 7, 13),
    ("manta", 8, 835, 192, 2, 7, 13),
    ("seeker", 8, 926, 192, 2, 4, 7),
    ("rival_tempest", 8, 954, 192, 2, 7, 13),
    ("rival_cinder", 8, 1045, 192, 2, 7, 13),
    ("rival_longbow", 8, 1136, 192, 2, 7, 13),
    ("rival_scythe", 8, 1227, 192, 2, 7, 13),
    ("rival_broadside", 8, 1318, 192, 2, 7, 13),
    ("rival_falcon", 8, 1409, 192, 2, 7, 13),
    ("missile", 8, 1500, 192, 2, 4, 7),
    ("blade", 8, 1528, 192, 1, 9, 9),
];
pub const LAYERS: u32 = 15;
pub const SHEET: u32 = 3072;
pub const SURFACE_DIV: u32 = 2;
