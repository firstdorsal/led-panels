// Case for PCB and Power Supply
// Inner dimensions: 190mm x 100mm x 60mm

// Parameters
inner_width = 210;   // 21cm (increased for power plug clearance)
inner_depth = 75;    // 7.5cm (reduced - PCB + PSU fit)
inner_height = 70;   // 7cm (increased for airflow)

wall_thickness = 3.5;
bottom_thickness = 3.5;

// Lid parameters
lid_thickness = 3.5;  // thickness of lid top
lid_height = 4;       // height of inner lip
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
hole_spacing = 23;  // distance between holes (center to center)
hole_z_height = 40;  // height of hole center from bottom (4cm)

// IEC C14 power socket parameters (+X side) - mounted vertically (hochkant)
iec_cutout_width = 19;    // y direction (1.9cm)
iec_cutout_height = 27;   // z direction (2.7cm)
iec_screw_spacing = 40;   // center to center (now vertical)
iec_screw_diameter = 3.2; // M3 with tolerance
iec_y_offset = 15;        // shift towards +Y from center (reduced for smaller depth)

// USB-C port parameters (+X side)
usbc_width = 9.5;
usbc_height = 3.5;
usbc_y_offset = -25;  // shift towards -Y from center

// USB-C PCB socket parameters
usbc_socket_width = 20;   // y direction (total width)
usbc_socket_depth = 15;   // x direction (into box)
usbc_pcb_width = 10;      // width of USB-C PCB (1cm)
usbc_wall_height = 3;     // height of side walls above socket

// Rail parameters - rail is on CLAMP, groove is in WALL
rail_width = 1.2;    // width of rail (y direction) - must be less than wall_thickness!
rail_depth = 3;      // how far rail sticks out (x direction)
rail_tolerance = 0.3; // gap for sliding fit

// Bottom pin parameters - pins on clamp bottom, holes in lower wall
pin_width = 4;       // x dimension
pin_depth = 2;       // y dimension (into the wall)
pin_height = 3;      // z dimension (how far it sticks down)
pin_tolerance = 0.3; // gap for fit

// Calculated hole positions
holes_total_width = (hole_count - 1) * hole_spacing;
holes_start_x = wall_thickness + (inner_width - holes_total_width) / 2;

// Clamp dimensions (narrower, with corner posts on sides)
clamp_margin = 12;  // margin beyond outer holes
clamp_start_x = holes_start_x - hole_diameter/2 - clamp_margin;
clamp_end_x = holes_start_x + holes_total_width + hole_diameter/2 + clamp_margin;
clamp_width = clamp_end_x - clamp_start_x;
clamp_height = outer_height - hole_z_height;

module base_box() {
    groove_width = rail_width + rail_tolerance;
    groove_depth = rail_depth + rail_tolerance;

    difference() {
        // Outer shell (rounded corners)
        rounded_box(outer_width, outer_depth, outer_height, corner_radius);

        // Inner cavity (square corners)
        translate([wall_thickness, wall_thickness, bottom_thickness])
            cube([inner_width, inner_depth, inner_height + 1]);

        // Cut away front wall above hole center - ONLY middle section (between corner posts)
        translate([clamp_start_x, -1, hole_z_height])
            cube([clamp_width, wall_thickness + 2, outer_height]);

        // Semi-circular notches at top of lower front wall
        for (i = [0:hole_count - 1]) {
            translate([holes_start_x + i * hole_spacing, -1, hole_z_height])
                rotate([-90, 0, 0])
                    cylinder(h = wall_thickness + 2, d = hole_diameter, $fn = 48);
        }

        // IEC C14 power socket on +X side (vertical/hochkant)
        translate([outer_width - wall_thickness - 1, outer_depth / 2 + iec_y_offset, outer_height / 2]) {
            // Rectangular cutout
            rotate([0, 90, 0])
                translate([-iec_cutout_height / 2, -iec_cutout_width / 2, 0])
                    cube([iec_cutout_height, iec_cutout_width, wall_thickness + 2]);
            // Screw holes (vertical - above and below)
            rotate([0, 90, 0]) {
                translate([-iec_screw_spacing / 2, 0, 0])
                    cylinder(h = wall_thickness + 2, d = iec_screw_diameter, $fn = 24);
                translate([iec_screw_spacing / 2, 0, 0])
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

        // GROOVES in corner posts for clamp rails
        // Left groove (cut into left corner post, opens toward +x)
        translate([clamp_start_x - groove_depth, (wall_thickness - groove_width) / 2, hole_z_height])
            cube([groove_depth + 1, groove_width, clamp_height + 1]);

        // Right groove (cut into right corner post, opens toward -x)
        translate([clamp_end_x - 1, (wall_thickness - groove_width) / 2, hole_z_height])
            cube([groove_depth + 1, groove_width, clamp_height + 1]);

        // PCB mounting slots with counterbore (rails for Y-axis adjustment)
        pcb_x = wall_thickness + (inner_width - pcb_width) / 2;
        pcb_y = wall_thickness + 10;
        mount_start_x = pcb_x + (pcb_width - pcb_mount_spacing_x) / 2;
        mount_start_y = pcb_y + (pcb_depth - pcb_mount_spacing_y) / 2;

        for (dx = [0, pcb_mount_spacing_x]) {
            for (dy = [0, pcb_mount_spacing_y]) {
                translate([mount_start_x + dx, mount_start_y + dy, -1]) {
                    // Through slot for screw (extends in -Y direction, toward front)
                    hull() {
                        cylinder(h = bottom_thickness + 2, d = pcb_mount_hole_d, $fn = 24);
                        translate([0, -pcb_mount_slot_length, 0])
                            cylinder(h = bottom_thickness + 2, d = pcb_mount_hole_d, $fn = 24);
                    }
                    // Counterbore slot for screw head (from bottom)
                    hull() {
                        cylinder(h = pcb_mount_head_h + 1, d = pcb_mount_head_d, $fn = 24);
                        translate([0, -pcb_mount_slot_length, 0])
                            cylinder(h = pcb_mount_head_h + 1, d = pcb_mount_head_d, $fn = 24);
                    }
                }
            }
        }

        // PSU mounting holes in back wall (2 holes: top-left and bottom-right)
        psu_x = wall_thickness;  // PSU is at left side
        psu_z = bottom_thickness;

        // Top-left hole
        translate([psu_x + psu_mount_edge_x, outer_depth - wall_thickness - 1, psu_z + psu_height - psu_mount_edge_z])
            rotate([-90, 0, 0]) {
                cylinder(h = wall_thickness + 2, d = psu_mount_hole_d, $fn = 24);
                translate([0, 0, wall_thickness - psu_mount_head_h + 1])
                    cylinder(h = psu_mount_head_h + 1, d = psu_mount_head_d, $fn = 24);
            }

        // Bottom-right hole
        translate([psu_x + psu_width - psu_mount_edge_x, outer_depth - wall_thickness - 1, psu_z + psu_mount_edge_z])
            rotate([-90, 0, 0]) {
                cylinder(h = wall_thickness + 2, d = psu_mount_hole_d, $fn = 24);
                translate([0, 0, wall_thickness - psu_mount_head_h + 1])
                    cylinder(h = psu_mount_head_h + 1, d = psu_mount_head_d, $fn = 24);
            }

        // Airflow outlet holes (hexagonal pattern in back wall above PSU)
        outlet_cols = floor((outlet_end_x - outlet_start_x) / outlet_spacing_x);
        outlet_rows = floor((outlet_end_z - outlet_start_z) / outlet_spacing_z);

        for (row = [0:outlet_rows]) {
            row_offset = (row % 2 == 0) ? 0 : outlet_spacing_x / 2;
            for (col = [0:outlet_cols]) {
                hx = wall_thickness + outlet_start_x + col * outlet_spacing_x + row_offset;
                hz = outlet_start_z + row * outlet_spacing_z;
                if (hx < wall_thickness + outlet_end_x) {
                    translate([hx, outer_depth - wall_thickness - 1, hz])
                        rotate([-90, 0, 0])
                            cylinder(h = wall_thickness + 2, d = outlet_hole_d, $fn = 6);
                }
            }
        }

        // Fan hole and mounting holes in left wall
        fan_center_y = wall_thickness + fan_y_offset + fan_size / 2;
        fan_center_z = bottom_thickness + fan_z_offset + fan_size / 2;

        // Main airflow hole
        translate([-1, fan_center_y, fan_center_z])
            rotate([0, 90, 0])
                cylinder(h = wall_thickness + 2, d = fan_hole_diameter, $fn = 48);

        // Fan mounting holes (4 corners)
        for (dy = [-1, 1]) {
            for (dz = [-1, 1]) {
                translate([-1, fan_center_y + dy * fan_mount_spacing / 2, fan_center_z + dz * fan_mount_spacing / 2])
                    rotate([0, 90, 0]) {
                        cylinder(h = wall_thickness + 2, d = fan_mount_hole_d, $fn = 24);
                        cylinder(h = fan_mount_head_h + 1, d = fan_mount_head_d, $fn = 24);
                    }
            }
        }

        // PIN HOLES in lower front wall (between and outside connector holes)
        pin_hole_width = pin_width + pin_tolerance;
        pin_hole_depth = pin_depth + pin_tolerance;
        pin_hole_height = pin_height + pin_tolerance;
        // Between holes
        for (i = [0:hole_count - 2]) {
            translate([holes_start_x + i * hole_spacing + hole_spacing/2 - pin_hole_width/2,
                       (wall_thickness - pin_hole_depth) / 2,
                       hole_z_height - pin_hole_height])
                cube([pin_hole_width, pin_hole_depth, pin_hole_height + 1]);
        }
        // Left of first hole
        translate([holes_start_x - hole_spacing/2 - pin_hole_width/2,
                   (wall_thickness - pin_hole_depth) / 2,
                   hole_z_height - pin_hole_height])
            cube([pin_hole_width, pin_hole_depth, pin_hole_height + 1]);
        // Right of last hole
        translate([holes_start_x + (hole_count - 1) * hole_spacing + hole_spacing/2 - pin_hole_width/2,
                   (wall_thickness - pin_hole_depth) / 2,
                   hole_z_height - pin_hole_height])
            cube([pin_hole_width, pin_hole_depth, pin_hole_height + 1]);
    }

    // USB-C PCB socket (behind USB-C hole, from floor to hole)
    usbc_hole_z = outer_height / 2 - usbc_height / 2;  // bottom of USB-C hole
    usbc_socket_x = outer_width - wall_thickness - usbc_socket_depth;
    usbc_socket_y = outer_depth / 2 + usbc_y_offset - usbc_socket_width / 2;
    usbc_side_wall_width = (usbc_socket_width - usbc_pcb_width) / 2;

    // Main socket platform
    translate([usbc_socket_x, usbc_socket_y, bottom_thickness])
        cube([usbc_socket_depth, usbc_socket_width, usbc_hole_z - bottom_thickness]);

    // Left side wall (extends upward)
    translate([usbc_socket_x, usbc_socket_y, usbc_hole_z])
        cube([usbc_socket_depth, usbc_side_wall_width, usbc_wall_height]);

    // Right side wall (extends upward)
    translate([usbc_socket_x, usbc_socket_y + usbc_socket_width - usbc_side_wall_width, usbc_hole_z])
        cube([usbc_socket_depth, usbc_side_wall_width, usbc_wall_height]);
}


// Front clamp (pillory style - with protruding rails on sides)
module front_clamp() {
    difference() {
        union() {
            // Main clamp body
            translate([clamp_start_x, 0, 0])
                cube([clamp_width, wall_thickness, clamp_height]);

            // Left rail (protrudes from left side in -x direction)
            translate([clamp_start_x - rail_depth, (wall_thickness - rail_width) / 2, 0])
                cube([rail_depth, rail_width, clamp_height]);

            // Right rail (protrudes from right side in +x direction)
            translate([clamp_end_x, (wall_thickness - rail_width) / 2, 0])
                cube([rail_depth, rail_width, clamp_height]);

            // Bottom pins (between and outside holes, protrude downward)
            // Between holes
            for (i = [0:hole_count - 2]) {
                translate([holes_start_x + i * hole_spacing + hole_spacing/2 - pin_width/2,
                           (wall_thickness - pin_depth) / 2,
                           -pin_height])
                    cube([pin_width, pin_depth, pin_height]);
            }
            // Left of first hole
            translate([holes_start_x - hole_spacing/2 - pin_width/2,
                       (wall_thickness - pin_depth) / 2,
                       -pin_height])
                cube([pin_width, pin_depth, pin_height]);
            // Right of last hole
            translate([holes_start_x + (hole_count - 1) * hole_spacing + hole_spacing/2 - pin_width/2,
                       (wall_thickness - pin_depth) / 2,
                       -pin_height])
                cube([pin_width, pin_depth, pin_height]);
        }

        // Semi-circular notches at bottom
        for (i = [0:hole_count - 1]) {
            translate([holes_start_x + i * hole_spacing, -1, 0])
                rotate([-90, 0, 0])
                    cylinder(h = wall_thickness + 2, d = hole_diameter, $fn = 48);
        }
    }
}

module lid() {
    lip_width = inner_width + 2 * lid_lip - 2 * lid_tolerance;
    lip_depth = inner_depth + 2 * lid_lip - 2 * lid_tolerance;

    // Main lid top
    rounded_box(outer_width, outer_depth, lid_thickness, corner_radius);

    // Inner lip that fits inside the box
    translate([wall_thickness - lid_lip + lid_tolerance,
               wall_thickness - lid_lip + lid_tolerance,
               lid_thickness - 0.01])
        rounded_box(lip_width, lip_depth, lid_height, corner_radius - wall_thickness/2);
}

// Render mode: "parts" or "assembled"
render_mode = "parts";

// Component visualization (set to true to show)
show_power_supply = true;
show_power_plug = true;
show_pcb = true;
show_fan = true;

// Fan dimensions (40mm fan)
fan_size = 40;
fan_depth = 10;
fan_hole_diameter = 36;      // airflow hole
fan_mount_spacing = 32;      // screw hole spacing (center to center)
fan_mount_hole_d = 3;        // M3 screw holes
fan_mount_head_d = 6;        // M3 screw head
fan_mount_head_h = 2;        // counterbore depth
fan_y_offset = 5;            // distance from front wall
fan_z_offset = 15;           // height above floor (centered: (70-40)/2 = 15)

// Airflow outlet (hexagonal pattern in back wall above PSU)
outlet_hole_d = 6;           // hole diameter
outlet_spacing_x = 9;        // horizontal spacing
outlet_spacing_z = 8;        // vertical spacing
outlet_start_x = 10;         // start x offset from left wall
outlet_end_x = 200;          // end x (full width)
outlet_start_z = 55;         // start z (above PSU ~52)
outlet_end_z = 70;           // end z

// Power supply dimensions
psu_width = 178;   // x - along back wall (17.8cm)
psu_depth = 25;    // y - thickness
psu_height = 49;   // z - height (4.9cm)

// PSU mounting holes
psu_mount_hole_d = 3;       // M3 screw hole
psu_mount_head_d = 6;       // M3 screw head diameter
psu_mount_head_h = 2;       // screw head height
psu_mount_edge_x = 5;       // distance from left/right edge
psu_mount_edge_z = 7.5;     // distance from top/bottom edge

// Power plug dimensions (2.5cm x 2.7cm x 2cm) - vertical orientation
plug_width = 25;   // y - along wall (narrower when vertical)
plug_height = 27;  // z - height (taller when vertical)
plug_depth = 20;   // x - how far it sticks through

// PCB dimensions (13cm x 3.8cm x 4.5cm with components)
pcb_width = 130;   // x
pcb_depth = 38;    // y
pcb_height = 50;   // z - including components (5cm)

// PCB mounting holes (rails for Y-axis adjustment)
pcb_mount_spacing_x = 122;  // 12.2cm
pcb_mount_spacing_y = 31;   // 3.1cm
pcb_mount_hole_d = 3;       // M3 screw hole
pcb_mount_head_d = 6;       // M3 screw head diameter
pcb_mount_head_h = 2;       // screw head height (counterbore depth)
pcb_mount_slot_length = 5;  // slot length for Y-axis adjustment

module power_supply() {
    color("silver", 0.7)
        cube([psu_width, psu_depth, psu_height]);
}

module power_plug() {
    color("darkgray", 0.8)
        cube([plug_depth, plug_width, plug_height]);
}

module pcb() {
    color("green", 0.7)
        cube([pcb_width, pcb_depth, pcb_height]);
}

module fan() {
    color("black", 0.7)
        cube([fan_depth, fan_size, fan_size]);
}

if (render_mode == "parts") {
    // Base box
    base_box();

    // Front clamp (flipped for printing - pins up)
    translate([0, -wall_thickness - 10, clamp_height])
        rotate([180, 0, 0])
            front_clamp();

    // Lid (positioned for viewing)
    translate([0, outer_depth + 10, 0])
        lid();
} else {
    // Assembled view
    base_box();
    translate([0, 0, hole_z_height])
        front_clamp();

    // Components
    if (show_power_supply) {
        // Power supply - flat against back wall, left side
        translate([wall_thickness,
                   outer_depth - wall_thickness - psu_depth,
                   bottom_thickness])
            power_supply();
    }

    if (show_power_plug) {
        // Power plug - at IEC socket location on +X side
        translate([outer_width - wall_thickness - plug_depth,
                   outer_depth / 2 + iec_y_offset - plug_width / 2,
                   outer_height / 2 - plug_height / 2])
            power_plug();
    }

    if (show_pcb) {
        // PCB - centered on x axis, 10mm from front wall
        translate([wall_thickness + (inner_width - pcb_width) / 2,
                   wall_thickness + 10,
                   bottom_thickness])
            pcb();
    }

    if (show_fan) {
        // Fan - on left side, against left wall
        translate([wall_thickness,
                   wall_thickness + fan_y_offset,
                   bottom_thickness + fan_z_offset])
            fan();
    }
}
