// Cable Hook with mounting holes
// Flat back and top, round hook extending outward

// Parameters
hook_width = 30;        // 3cm wide (X direction)
hook_depth = 40;        // 4cm deep (Y direction, how far it sticks out)
hook_start_z = 60;      // round part starts 6cm down from top

// Hook shape parameters
thickness = 8;          // wall thickness
hook_radius = 15;       // radius of the curved hook part
back_plate_height = 30; // total height of back plate

// Mounting hole parameters
mount_hole_d = 4;       // screw hole diameter
mount_hole_spacing = 18; // distance between holes (Z direction, 6mm from edges)
mount_hole_z = 8;       // distance from top (closer to y+)

// Countersink for screw heads
countersink_d = 8;
countersink_depth = 2;

module hook_profile() {
    // 2D profile - back plate + bottom plate + front lip
    union() {
        // Back plate
        square([thickness, back_plate_height]);

        // Bottom plate extending 9cm into x+ direction
        square([90, thickness]);

        // Front lip extending 2cm into y+ direction
        translate([90 - thickness, 0])
            square([thickness, 20]);

        // Hook with filled corner
        hook_radius = 25;
        hook_center_x = 90 - hook_radius;
        hook_center_y = hook_radius;

        difference() {
            union() {
                // 5/8 circle hook outer shape
                translate([hook_center_x, hook_center_y])
                    difference() {
                        circle(r = hook_radius, $fn = 48);
                        // Remove bottom-left quadrant
                        translate([-hook_radius, -hook_radius])
                            square([hook_radius, hook_radius]);
                        // Remove additional 1/8 (45°) from upper-left
                        rotate([0, 0, 135])
                            translate([0, 0])
                                square([hook_radius + 1, hook_radius + 1]);
                    }

                // Fill corner - solid rectangle from bottom plate to hook center
                translate([hook_center_x, thickness])
                    square([hook_radius, hook_center_y - thickness]);
            }

            // Cut out the inner hook opening
            translate([hook_center_x, hook_center_y])
                circle(r = hook_radius - thickness, $fn = 48);
        }
    }
}

module hook() {
    difference() {
        // Extrude the 2D profile
        linear_extrude(height = hook_width)
            hook_profile();

        // Mounting holes (from inside +Y toward wall -Y)
        hole_start_x = (hook_width - mount_hole_spacing) / 2;
        for (dx = [0, mount_hole_spacing]) {
            translate([thickness + 1, back_plate_height - mount_hole_z, hole_start_x + dx]) {
                // Through hole
                rotate([0, -90, 0])
                    cylinder(h = thickness + 2, d = mount_hole_d, $fn = 24);
                // Countersink on inside face
                rotate([0, -90, 0])
                    cylinder(h = countersink_depth + 1, d = countersink_d, $fn = 24);
            }
        }
    }
}

hook();
