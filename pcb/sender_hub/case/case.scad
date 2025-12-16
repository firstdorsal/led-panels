// Case for PCB and Power Supply
// Inner dimensions: 190mm x 100mm x 30mm

// Parameters
inner_width = 190;   // 19cm
inner_depth = 100;   // 10cm
inner_height = 30;   // 3cm

wall_thickness = 2.5;
bottom_thickness = 2.5;

// Lid parameters
lid_height = 8;
lid_lip = 1.5;  // Overlap lip for lid fit
lid_tolerance = 0.3;  // Gap for lid to fit

// Corner radius
corner_radius = 3;

// Calculated dimensions
outer_width = inner_width + 2 * wall_thickness;
outer_depth = inner_depth + 2 * wall_thickness;
outer_height = inner_height + bottom_thickness;

// Modules
module rounded_box(w, d, h, r) {
    hull() {
        for (x = [r, w - r]) {
            for (y = [r, d - r]) {
                translate([x, y, 0])
                    cylinder(h = h, r = r, $fn = 32);
            }
        }
    }
}

// Hole parameters (front side)
hole_diameter = 16;
hole_count = 5;
hole_spacing = 38;  // distance between holes (adjust as needed)

// IEC C14 power socket parameters (+X side)
iec_cutout_width = 28;
iec_cutout_height = 20;
iec_screw_spacing = 40;  // center to center
iec_screw_diameter = 3.2;  // M3 with tolerance
iec_y_offset = 25;  // shift towards +Y from center

// USB-C port parameters (+X side)
usbc_width = 9.5;
usbc_height = 3.5;
usbc_y_offset = -25;  // shift towards -Y from center

module base_box() {
    difference() {
        // Outer shell (rounded corners)
        rounded_box(outer_width, outer_depth, outer_height, corner_radius);

        // Inner cavity (square corners)
        translate([wall_thickness, wall_thickness, bottom_thickness])
            cube([inner_width, inner_depth, inner_height + 1]);

        // 5 holes on the front side (long side, y=0)
        holes_total_width = (hole_count - 1) * hole_spacing;
        holes_start_x = wall_thickness + (inner_width - holes_total_width) / 2;
        for (i = [0:hole_count - 1]) {
            translate([holes_start_x + i * hole_spacing, -1, outer_height / 2])
                rotate([-90, 0, 0])
                    cylinder(h = wall_thickness + 2, d = hole_diameter, $fn = 48);
        }

        // IEC C14 power socket on +X side
        translate([outer_width - wall_thickness - 1, outer_depth / 2 + iec_y_offset, outer_height / 2]) {
            // Rectangular cutout
            rotate([0, 90, 0])
                translate([-iec_cutout_height / 2, -iec_cutout_width / 2, 0])
                    cube([iec_cutout_height, iec_cutout_width, wall_thickness + 2]);
            // Screw holes
            rotate([0, 90, 0]) {
                translate([0, -iec_screw_spacing / 2, 0])
                    cylinder(h = wall_thickness + 2, d = iec_screw_diameter, $fn = 24);
                translate([0, iec_screw_spacing / 2, 0])
                    cylinder(h = wall_thickness + 2, d = iec_screw_diameter, $fn = 24);
            }
        }

        // USB-C port on +X side (rounded rectangle)
        translate([outer_width - wall_thickness - 1, outer_depth / 2 + usbc_y_offset, outer_height / 2])
            rotate([0, 90, 0])
                hull() {
                    translate([0, -(usbc_width - usbc_height) / 2, 0])
                        cylinder(h = wall_thickness + 2, d = usbc_height, $fn = 24);
                    translate([0, (usbc_width - usbc_height) / 2, 0])
                        cylinder(h = wall_thickness + 2, d = usbc_height, $fn = 24);
                }
    }
}

module lid() {
    lip_inset = wall_thickness - lid_lip;
    lip_width = inner_width + 2 * lid_lip - 2 * lid_tolerance;
    lip_depth = inner_depth + 2 * lid_lip - 2 * lid_tolerance;

    // Main lid top
    rounded_box(outer_width, outer_depth, bottom_thickness, corner_radius);

    // Inner lip that fits inside the box
    translate([wall_thickness - lid_lip + lid_tolerance,
               wall_thickness - lid_lip + lid_tolerance,
               bottom_thickness - 0.01])
        rounded_box(lip_width, lip_depth, lid_height, corner_radius - wall_thickness/2);
}

// Render
// Base box
base_box();

// Lid (positioned above for viewing, move to origin for printing)
translate([0, outer_depth + 10, 0])
    lid();

// Uncomment to see assembled view:
// translate([0, 0, outer_height + lid_height])
//     rotate([180, 0, 0])
//         translate([0, -outer_depth, -bottom_thickness])
//             lid();
