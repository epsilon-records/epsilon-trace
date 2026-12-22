# Gherkin to Rust coverage

Each link points to the scenario or expanded example row. Run a case with `cargo test --lib NAME` using its full Rust path. The four PPM serialization cases stay in Python because Rust emits JPEG.

## camera

Source SHA-256 `24e9ef45c03fbdcbe61706733d6c019b3857e4922038acb09d0a0f4133d68132`

| Source | Executable case |
|---|---|
| [Constructing a camera](../features/camera.feature#L3) | `spec::camera::line_3_constructing_a_camera` |
| [The pixel size for a horizontal canvas](../features/camera.feature#L13) | `spec::camera::line_13_the_pixel_size_for_a_horizontal_canvas` |
| [The pixel size for a vertical canvas](../features/camera.feature#L17) | `spec::camera::line_17_the_pixel_size_for_a_vertical_canvas` |
| [Constructing a ray through the center of the canvas](../features/camera.feature#L21) | `spec::camera::line_21_constructing_a_ray_through_the_center_of_the_canvas` |
| [Constructing a ray through a corner of the canvas](../features/camera.feature#L27) | `spec::camera::line_27_constructing_a_ray_through_a_corner_of_the_canvas` |
| [Constructing a ray when the camera is transformed](../features/camera.feature#L33) | `spec::camera::line_33_constructing_a_ray_when_the_camera_is_transformed` |
| [Rendering a world with a camera](../features/camera.feature#L40) | `spec::camera::line_40_rendering_a_world_with_a_camera` |

## canvas

Source SHA-256 `67fbda87f622ee94220f2e420023724167e0e80334636e80a99be9f4688ccdc4`

| Source | Executable case |
|---|---|
| [Creating a canvas](../features/canvas.feature#L3) | `spec::canvas::line_3_creating_a_canvas` |
| [Writing pixels to a canvas](../features/canvas.feature#L9) | `spec::canvas::line_9_writing_pixels_to_a_canvas` |
| [Constructing the PPM header](../features/canvas.feature#L15) | `behave features/canvas.feature:15` |
| [Constructing the PPM pixel data](../features/canvas.feature#L25) | `behave features/canvas.feature:25` |
| [Splitting long lines in PPM files](../features/canvas.feature#L41) | `behave features/canvas.feature:41` |
| [PPM files are terminated by a newline character](../features/canvas.feature#L53) | `behave features/canvas.feature:53` |

## cones

Source SHA-256 `7683292cb9d87ce5185daf272d6ee52f3534d1df46ee2c353531f031822246dc`

| Source | Executable case |
|---|---|
| [Intersecting a cone with a ray -- @1.1 ](../features/cones.feature#L14) | `spec::cones::line_14_intersecting_a_cone_with_a_ray_1_1` |
| [Intersecting a cone with a ray -- @1.2 ](../features/cones.feature#L15) | `spec::cones::line_15_intersecting_a_cone_with_a_ray_1_2` |
| [Intersecting a cone with a ray -- @1.3 ](../features/cones.feature#L16) | `spec::cones::line_16_intersecting_a_cone_with_a_ray_1_3` |
| [Intersecting a cone with a ray parallel to one of its halves](../features/cones.feature#L18) | `spec::cones::line_18_intersecting_a_cone_with_a_ray_parallel_to_one_of_its_halves` |
| [Intersecting a cone's end caps -- @1.1 ](../features/cones.feature#L38) | `spec::cones::line_38_intersecting_a_cone_s_end_caps_1_1` |
| [Intersecting a cone's end caps -- @1.2 ](../features/cones.feature#L39) | `spec::cones::line_39_intersecting_a_cone_s_end_caps_1_2` |
| [Intersecting a cone's end caps -- @1.3 ](../features/cones.feature#L40) | `spec::cones::line_40_intersecting_a_cone_s_end_caps_1_3` |
| [Computing the normal vector on a cone -- @1.1 ](../features/cones.feature#L49) | `spec::cones::line_49_computing_the_normal_vector_on_a_cone_1_1` |
| [Computing the normal vector on a cone -- @1.2 ](../features/cones.feature#L50) | `spec::cones::line_50_computing_the_normal_vector_on_a_cone_1_2` |
| [Computing the normal vector on a cone -- @1.3 ](../features/cones.feature#L51) | `spec::cones::line_51_computing_the_normal_vector_on_a_cone_1_3` |

## cubes

Source SHA-256 `fedbaa3ad53370493363726c82fd343d8477c4d33b27f7e4fddf3a471916f5ee`

| Source | Executable case |
|---|---|
| [A ray intersects a cube -- @1.1 ](../features/cubes.feature#L13) | `spec::cubes::line_13_a_ray_intersects_a_cube_1_1` |
| [A ray intersects a cube -- @1.2 ](../features/cubes.feature#L14) | `spec::cubes::line_14_a_ray_intersects_a_cube_1_2` |
| [A ray intersects a cube -- @1.3 ](../features/cubes.feature#L15) | `spec::cubes::line_15_a_ray_intersects_a_cube_1_3` |
| [A ray intersects a cube -- @1.4 ](../features/cubes.feature#L16) | `spec::cubes::line_16_a_ray_intersects_a_cube_1_4` |
| [A ray intersects a cube -- @1.5 ](../features/cubes.feature#L17) | `spec::cubes::line_17_a_ray_intersects_a_cube_1_5` |
| [A ray intersects a cube -- @1.6 ](../features/cubes.feature#L18) | `spec::cubes::line_18_a_ray_intersects_a_cube_1_6` |
| [A ray intersects a cube -- @1.7 ](../features/cubes.feature#L19) | `spec::cubes::line_19_a_ray_intersects_a_cube_1_7` |
| [A ray misses a cube -- @1.1 ](../features/cubes.feature#L29) | `spec::cubes::line_29_a_ray_misses_a_cube_1_1` |
| [A ray misses a cube -- @1.2 ](../features/cubes.feature#L30) | `spec::cubes::line_30_a_ray_misses_a_cube_1_2` |
| [A ray misses a cube -- @1.3 ](../features/cubes.feature#L31) | `spec::cubes::line_31_a_ray_misses_a_cube_1_3` |
| [A ray misses a cube -- @1.4 ](../features/cubes.feature#L32) | `spec::cubes::line_32_a_ray_misses_a_cube_1_4` |
| [A ray misses a cube -- @1.5 ](../features/cubes.feature#L33) | `spec::cubes::line_33_a_ray_misses_a_cube_1_5` |
| [A ray misses a cube -- @1.6 ](../features/cubes.feature#L34) | `spec::cubes::line_34_a_ray_misses_a_cube_1_6` |
| [The normal on the surface of a cube -- @1.1 ](../features/cubes.feature#L45) | `spec::cubes::line_45_the_normal_on_the_surface_of_a_cube_1_1` |
| [The normal on the surface of a cube -- @1.2 ](../features/cubes.feature#L46) | `spec::cubes::line_46_the_normal_on_the_surface_of_a_cube_1_2` |
| [The normal on the surface of a cube -- @1.3 ](../features/cubes.feature#L47) | `spec::cubes::line_47_the_normal_on_the_surface_of_a_cube_1_3` |
| [The normal on the surface of a cube -- @1.4 ](../features/cubes.feature#L48) | `spec::cubes::line_48_the_normal_on_the_surface_of_a_cube_1_4` |
| [The normal on the surface of a cube -- @1.5 ](../features/cubes.feature#L49) | `spec::cubes::line_49_the_normal_on_the_surface_of_a_cube_1_5` |
| [The normal on the surface of a cube -- @1.6 ](../features/cubes.feature#L50) | `spec::cubes::line_50_the_normal_on_the_surface_of_a_cube_1_6` |
| [The normal on the surface of a cube -- @1.7 ](../features/cubes.feature#L51) | `spec::cubes::line_51_the_normal_on_the_surface_of_a_cube_1_7` |
| [The normal on the surface of a cube -- @1.8 ](../features/cubes.feature#L52) | `spec::cubes::line_52_the_normal_on_the_surface_of_a_cube_1_8` |

## cylinders

Source SHA-256 `51a4e29ba9341b6bc4e8e68a85268fe9f2a8021511834703ce66c00583b2beb3`

| Source | Executable case |
|---|---|
| [A ray misses a cylinder -- @1.1 ](../features/cylinders.feature#L12) | `spec::cylinders::line_12_a_ray_misses_a_cylinder_1_1` |
| [A ray misses a cylinder -- @1.2 ](../features/cylinders.feature#L13) | `spec::cylinders::line_13_a_ray_misses_a_cylinder_1_2` |
| [A ray misses a cylinder -- @1.3 ](../features/cylinders.feature#L14) | `spec::cylinders::line_14_a_ray_misses_a_cylinder_1_3` |
| [A ray strikes a cylinder -- @1.1 ](../features/cylinders.feature#L27) | `spec::cylinders::line_27_a_ray_strikes_a_cylinder_1_1` |
| [A ray strikes a cylinder -- @1.2 ](../features/cylinders.feature#L28) | `spec::cylinders::line_28_a_ray_strikes_a_cylinder_1_2` |
| [A ray strikes a cylinder -- @1.3 ](../features/cylinders.feature#L29) | `spec::cylinders::line_29_a_ray_strikes_a_cylinder_1_3` |
| [Normal vector on a cylinder -- @1.1 ](../features/cylinders.feature#L38) | `spec::cylinders::line_38_normal_vector_on_a_cylinder_1_1` |
| [Normal vector on a cylinder -- @1.2 ](../features/cylinders.feature#L39) | `spec::cylinders::line_39_normal_vector_on_a_cylinder_1_2` |
| [Normal vector on a cylinder -- @1.3 ](../features/cylinders.feature#L40) | `spec::cylinders::line_40_normal_vector_on_a_cylinder_1_3` |
| [Normal vector on a cylinder -- @1.4 ](../features/cylinders.feature#L41) | `spec::cylinders::line_41_normal_vector_on_a_cylinder_1_4` |
| [The default minimum and maximum for a cylinder](../features/cylinders.feature#L43) | `spec::cylinders::line_43_the_default_minimum_and_maximum_for_a_cylinder` |
| [Intersecting a constrained cylinder -- @1.1 ](../features/cylinders.feature#L59) | `spec::cylinders::line_59_intersecting_a_constrained_cylinder_1_1` |
| [Intersecting a constrained cylinder -- @1.2 ](../features/cylinders.feature#L60) | `spec::cylinders::line_60_intersecting_a_constrained_cylinder_1_2` |
| [Intersecting a constrained cylinder -- @1.3 ](../features/cylinders.feature#L61) | `spec::cylinders::line_61_intersecting_a_constrained_cylinder_1_3` |
| [Intersecting a constrained cylinder -- @1.4 ](../features/cylinders.feature#L62) | `spec::cylinders::line_62_intersecting_a_constrained_cylinder_1_4` |
| [Intersecting a constrained cylinder -- @1.5 ](../features/cylinders.feature#L63) | `spec::cylinders::line_63_intersecting_a_constrained_cylinder_1_5` |
| [Intersecting a constrained cylinder -- @1.6 ](../features/cylinders.feature#L64) | `spec::cylinders::line_64_intersecting_a_constrained_cylinder_1_6` |
| [The default closed value for a cylinder](../features/cylinders.feature#L66) | `spec::cylinders::line_66_the_default_closed_value_for_a_cylinder` |
| [Intersecting the caps of a closed cylinder -- @1.1 ](../features/cylinders.feature#L82) | `spec::cylinders::line_82_intersecting_the_caps_of_a_closed_cylinder_1_1` |
| [Intersecting the caps of a closed cylinder -- @1.2 ](../features/cylinders.feature#L83) | `spec::cylinders::line_83_intersecting_the_caps_of_a_closed_cylinder_1_2` |
| [Intersecting the caps of a closed cylinder -- @1.3 ](../features/cylinders.feature#L84) | `spec::cylinders::line_84_intersecting_the_caps_of_a_closed_cylinder_1_3` |
| [Intersecting the caps of a closed cylinder -- @1.4 ](../features/cylinders.feature#L85) | `spec::cylinders::line_85_intersecting_the_caps_of_a_closed_cylinder_1_4` |
| [Intersecting the caps of a closed cylinder -- @1.5 ](../features/cylinders.feature#L86) | `spec::cylinders::line_86_intersecting_the_caps_of_a_closed_cylinder_1_5` |
| [The normal vector on a cylinder's end caps -- @1.1 ](../features/cylinders.feature#L98) | `spec::cylinders::line_98_the_normal_vector_on_a_cylinder_s_end_caps_1_1` |
| [The normal vector on a cylinder's end caps -- @1.2 ](../features/cylinders.feature#L99) | `spec::cylinders::line_99_the_normal_vector_on_a_cylinder_s_end_caps_1_2` |
| [The normal vector on a cylinder's end caps -- @1.3 ](../features/cylinders.feature#L100) | `spec::cylinders::line_100_the_normal_vector_on_a_cylinder_s_end_caps_1_3` |
| [The normal vector on a cylinder's end caps -- @1.4 ](../features/cylinders.feature#L101) | `spec::cylinders::line_101_the_normal_vector_on_a_cylinder_s_end_caps_1_4` |
| [The normal vector on a cylinder's end caps -- @1.5 ](../features/cylinders.feature#L102) | `spec::cylinders::line_102_the_normal_vector_on_a_cylinder_s_end_caps_1_5` |
| [The normal vector on a cylinder's end caps -- @1.6 ](../features/cylinders.feature#L103) | `spec::cylinders::line_103_the_normal_vector_on_a_cylinder_s_end_caps_1_6` |

## groups

Source SHA-256 `5ffdfcd0d38bb570e42425b9238234621c6c0e70714804ce12aa89a086a1674e`

| Source | Executable case |
|---|---|
| [Creating a new group](../features/groups.feature#L3) | `spec::groups::line_3_creating_a_new_group` |
| [Adding a child to a group](../features/groups.feature#L8) | `spec::groups::line_8_adding_a_child_to_a_group` |
| [Intersecting a ray with an empty group](../features/groups.feature#L16) | `spec::groups::line_16_intersecting_a_ray_with_an_empty_group` |
| [Intersecting a ray with a nonempty group](../features/groups.feature#L22) | `spec::groups::line_22_intersecting_a_ray_with_a_nonempty_group` |
| [Intersecting a transformed group](../features/groups.feature#L40) | `spec::groups::line_40_intersecting_a_transformed_group` |

## intersections

Source SHA-256 `c60b279d28883b7ea85c7ae987dd64e377b44285f48789e0ad2366ff5706538e`

| Source | Executable case |
|---|---|
| [An intersection encapsulates t and object](../features/intersections.feature#L3) | `spec::intersections::line_3_an_intersection_encapsulates_t_and_object` |
| [Precomputing the state of an intersection](../features/intersections.feature#L9) | `spec::intersections::line_9_precomputing_the_state_of_an_intersection` |
| [Precomputing the reflection vector](../features/intersections.feature#L20) | `spec::intersections::line_20_precomputing_the_reflection_vector` |
| [The hit, when an intersection occurs on the outside](../features/intersections.feature#L27) | `spec::intersections::line_27_the_hit_when_an_intersection_occurs_on_the_outside` |
| [The hit, when an intersection occurs on the inside](../features/intersections.feature#L34) | `spec::intersections::line_34_the_hit_when_an_intersection_occurs_on_the_inside` |
| [The hit should offset the point](../features/intersections.feature#L45) | `spec::intersections::line_45_the_hit_should_offset_the_point` |
| [The under point is offset below the surface](../features/intersections.feature#L54) | `spec::intersections::line_54_the_under_point_is_offset_below_the_surface` |
| [Aggregating intersections](../features/intersections.feature#L64) | `spec::intersections::line_64_aggregating_intersections` |
| [The hit, when all intersections have positive t](../features/intersections.feature#L73) | `spec::intersections::line_73_the_hit_when_all_intersections_have_positive_t` |
| [The hit, when some intersections have negative t](../features/intersections.feature#L81) | `spec::intersections::line_81_the_hit_when_some_intersections_have_negative_t` |
| [The hit, when all intersections have negative t](../features/intersections.feature#L89) | `spec::intersections::line_89_the_hit_when_all_intersections_have_negative_t` |
| [The hit is always the lowest nonnegative intersection](../features/intersections.feature#L97) | `spec::intersections::line_97_the_hit_is_always_the_lowest_nonnegative_intersection` |
| [Finding n1 and n2 at various intersections -- @1.1 ](../features/intersections.feature#L125) | `spec::intersections::line_125_finding_n1_and_n2_at_various_intersections_1_1` |
| [Finding n1 and n2 at various intersections -- @1.2 ](../features/intersections.feature#L126) | `spec::intersections::line_126_finding_n1_and_n2_at_various_intersections_1_2` |
| [Finding n1 and n2 at various intersections -- @1.3 ](../features/intersections.feature#L127) | `spec::intersections::line_127_finding_n1_and_n2_at_various_intersections_1_3` |
| [Finding n1 and n2 at various intersections -- @1.4 ](../features/intersections.feature#L128) | `spec::intersections::line_128_finding_n1_and_n2_at_various_intersections_1_4` |
| [Finding n1 and n2 at various intersections -- @1.5 ](../features/intersections.feature#L129) | `spec::intersections::line_129_finding_n1_and_n2_at_various_intersections_1_5` |
| [Finding n1 and n2 at various intersections -- @1.6 ](../features/intersections.feature#L130) | `spec::intersections::line_130_finding_n1_and_n2_at_various_intersections_1_6` |
| [The Schlick approximation under total internal reflection](../features/intersections.feature#L132) | `spec::intersections::line_132_the_schlick_approximation_under_total_internal_reflection` |
| [The Schlick approximation with a perpendicular viewing angle](../features/intersections.feature#L140) | `spec::intersections::line_140_the_schlick_approximation_with_a_perpendicular_viewing_angle` |
| [The Schlick approximation with small angle and n2 > n1](../features/intersections.feature#L148) | `spec::intersections::line_148_the_schlick_approximation_with_small_angle_and_n2_n1` |

## lights

Source SHA-256 `fcfaaf13ee872b6feadef6f23dee05547ca598e1c119c42a1c90bf2b16450db3`

| Source | Executable case |
|---|---|
| [A point light has a position and intensity](../features/lights.feature#L3) | `spec::lights::line_3_a_point_light_has_a_position_and_intensity` |

## materials

Source SHA-256 `672e7c878a82e5a22d86450f0f03dbd7f946a1808633916348f3e945df2ad552`

| Source | Executable case |
|---|---|
| [The default material](../features/materials.feature#L7) | `spec::materials::line_7_the_default_material` |
| [Reflectivity for the default material](../features/materials.feature#L15) | `spec::materials::line_15_reflectivity_for_the_default_material` |
| [Transparency and Refractive Index for the default material](../features/materials.feature#L19) | `spec::materials::line_19_transparency_and_refractive_index_for_the_default_material` |
| [Lighting with the eye between the light and the surface](../features/materials.feature#L24) | `spec::materials::line_24_lighting_with_the_eye_between_the_light_and_the_surface` |
| [Lighting with the eye between light and surface, eye offset 45°](../features/materials.feature#L31) | `spec::materials::line_31_lighting_with_the_eye_between_light_and_surface_eye_offset_45` |
| [Lighting with eye opposite surface, light offset 45°](../features/materials.feature#L38) | `spec::materials::line_38_lighting_with_eye_opposite_surface_light_offset_45` |
| [Lighting with eye in the path of the reflection vector](../features/materials.feature#L45) | `spec::materials::line_45_lighting_with_eye_in_the_path_of_the_reflection_vector` |
| [Lighting with the light behind the surface](../features/materials.feature#L52) | `spec::materials::line_52_lighting_with_the_light_behind_the_surface` |
| [Lighting with the surface in shadow](../features/materials.feature#L59) | `spec::materials::line_59_lighting_with_the_surface_in_shadow` |
| [Lighting with a pattern applied](../features/materials.feature#L67) | `spec::materials::line_67_lighting_with_a_pattern_applied` |

## matrices

Source SHA-256 `53fb64c9880e20c92dc67a398d1373bc38717cb6db0ef8e5069def0ec8edb380`

| Source | Executable case |
|---|---|
| [Constructing and inspecting a 4x4 matrix](../features/matrices.feature#L3) | `spec::matrices::line_3_constructing_and_inspecting_a_4x4_matrix` |
| [A 2x2 matrix ought to be representable](../features/matrices.feature#L17) | `spec::matrices::line_17_a_2x2_matrix_ought_to_be_representable` |
| [A 3x3 matrix ought to be representable](../features/matrices.feature#L26) | `spec::matrices::line_26_a_3x3_matrix_ought_to_be_representable` |
| [Matrix equality with identical matrices](../features/matrices.feature#L35) | `spec::matrices::line_35_matrix_equality_with_identical_matrices` |
| [Matrix equality with different matrices](../features/matrices.feature#L48) | `spec::matrices::line_48_matrix_equality_with_different_matrices` |
| [Multiplying two matrices](../features/matrices.feature#L61) | `spec::matrices::line_61_multiplying_two_matrices` |
| [A matrix multiplied by a tuple](../features/matrices.feature#L78) | `spec::matrices::line_78_a_matrix_multiplied_by_a_tuple` |
| [Multiplying a matrix by the identity matrix](../features/matrices.feature#L87) | `spec::matrices::line_87_multiplying_a_matrix_by_the_identity_matrix` |
| [Multiplying the identity matrix by a tuple](../features/matrices.feature#L95) | `spec::matrices::line_95_multiplying_the_identity_matrix_by_a_tuple` |
| [Transposing a matrix](../features/matrices.feature#L99) | `spec::matrices::line_99_transposing_a_matrix` |
| [Transposing the identity matrix](../features/matrices.feature#L111) | `spec::matrices::line_111_transposing_the_identity_matrix` |
| [Calculating the determinant of a 2x2 matrix](../features/matrices.feature#L115) | `spec::matrices::line_115_calculating_the_determinant_of_a_2x2_matrix` |
| [A submatrix of a 3x3 matrix is a 2x2 matrix](../features/matrices.feature#L121) | `spec::matrices::line_121_a_submatrix_of_a_3x3_matrix_is_a_2x2_matrix` |
| [A submatrix of a 4x4 matrix is a 3x3 matrix](../features/matrices.feature#L130) | `spec::matrices::line_130_a_submatrix_of_a_4x4_matrix_is_a_3x3_matrix` |
| [Calculating a minor of a 3x3 matrix](../features/matrices.feature#L141) | `spec::matrices::line_141_calculating_a_minor_of_a_3x3_matrix` |
| [Calculating a cofactor of a 3x3 matrix](../features/matrices.feature#L150) | `spec::matrices::line_150_calculating_a_cofactor_of_a_3x3_matrix` |
| [Calculating the determinant of a 3x3 matrix](../features/matrices.feature#L160) | `spec::matrices::line_160_calculating_the_determinant_of_a_3x3_matrix` |
| [Calculating the determinant of a 4x4 matrix](../features/matrices.feature#L170) | `spec::matrices::line_170_calculating_the_determinant_of_a_4x4_matrix` |
| [Testing an invertible matrix for invertibility](../features/matrices.feature#L182) | `spec::matrices::line_182_testing_an_invertible_matrix_for_invertibility` |
| [Testing a noninvertible matrix for invertibility](../features/matrices.feature#L191) | `spec::matrices::line_191_testing_a_noninvertible_matrix_for_invertibility` |
| [Calculating the inverse of a matrix](../features/matrices.feature#L200) | `spec::matrices::line_200_calculating_the_inverse_of_a_matrix` |
| [Calculating the inverse of another matrix](../features/matrices.feature#L218) | `spec::matrices::line_218_calculating_the_inverse_of_another_matrix` |
| [Calculating the inverse of a third matrix](../features/matrices.feature#L230) | `spec::matrices::line_230_calculating_the_inverse_of_a_third_matrix` |
| [Multiplying a product by its inverse](../features/matrices.feature#L242) | `spec::matrices::line_242_multiplying_a_product_by_its_inverse` |

## obj_file

Source SHA-256 `f7a33244acf501a41a14383c9aaee25359840620af3ce6d9207be2952b03b6a4`

| Source | Executable case |
|---|---|
| [Ignoring unrecognized lines](../features/obj_file.feature#L3) | `spec::obj_file::line_3_ignoring_unrecognized_lines` |
| [Vertex records](../features/obj_file.feature#L15) | `spec::obj_file::line_15_vertex_records` |
| [Parsing triangle faces](../features/obj_file.feature#L29) | `spec::obj_file::line_29_parsing_triangle_faces` |
| [Triangulating polygons](../features/obj_file.feature#L51) | `spec::obj_file::line_51_triangulating_polygons` |
| [Triangles in groups](../features/obj_file.feature#L77) | `spec::obj_file::line_77_triangles_in_groups` |
| [Converting an OBJ file to a group](../features/obj_file.feature#L91) | `spec::obj_file::line_91_converting_an_obj_file_to_a_group` |
| [Vertex normal records](../features/obj_file.feature#L98) | `spec::obj_file::line_98_vertex_normal_records` |
| [Faces with normals](../features/obj_file.feature#L110) | `spec::obj_file::line_110_faces_with_normals` |
| [Vertex records with extra whitespace, alongside vt and vn records](../features/obj_file.feature#L137) | `spec::obj_file::line_137_vertex_records_with_extra_whitespace_alongside_vt_and_vn_records` |
| [Faces with texture and normal indices](../features/obj_file.feature#L150) | `spec::obj_file::line_150_faces_with_texture_and_normal_indices` |
| [Triangulating a polygon uses only that face's vertices](../features/obj_file.feature#L172) | `spec::obj_file::line_172_triangulating_a_polygon_uses_only_that_face_s_vertices` |
| [Converting an OBJ file to a group sets each triangle's parent](../features/obj_file.feature#L195) | `spec::obj_file::line_195_converting_an_obj_file_to_a_group_sets_each_triangle_s_parent` |

## patterns

Source SHA-256 `3cb63025a90ec2dd3c36f28738269522a2d1a8eb844e7673244ee83a1e79fe8a`

| Source | Executable case |
|---|---|
| [Creating a stripe pattern](../features/patterns.feature#L7) | `spec::patterns::line_7_creating_a_stripe_pattern` |
| [A stripe pattern is constant in y](../features/patterns.feature#L12) | `spec::patterns::line_12_a_stripe_pattern_is_constant_in_y` |
| [A stripe pattern is constant in z](../features/patterns.feature#L18) | `spec::patterns::line_18_a_stripe_pattern_is_constant_in_z` |
| [A stripe pattern alternates in x](../features/patterns.feature#L24) | `spec::patterns::line_24_a_stripe_pattern_alternates_in_x` |
| [Stripes with an object transformation](../features/patterns.feature#L33) | `spec::patterns::line_33_stripes_with_an_object_transformation` |
| [Stripes with a pattern transformation](../features/patterns.feature#L40) | `spec::patterns::line_40_stripes_with_a_pattern_transformation` |
| [Stripes with both an object and a pattern transformation](../features/patterns.feature#L47) | `spec::patterns::line_47_stripes_with_both_an_object_and_a_pattern_transformation` |
| [The default pattern transformation](../features/patterns.feature#L55) | `spec::patterns::line_55_the_default_pattern_transformation` |
| [Assigning a transformation](../features/patterns.feature#L59) | `spec::patterns::line_59_assigning_a_transformation` |
| [A pattern with an object transformation](../features/patterns.feature#L64) | `spec::patterns::line_64_a_pattern_with_an_object_transformation` |
| [A pattern with a pattern transformation](../features/patterns.feature#L71) | `spec::patterns::line_71_a_pattern_with_a_pattern_transformation` |
| [A pattern with both an object and a pattern transformation](../features/patterns.feature#L78) | `spec::patterns::line_78_a_pattern_with_both_an_object_and_a_pattern_transformation` |
| [A gradient linearly interpolates between colors](../features/patterns.feature#L86) | `spec::patterns::line_86_a_gradient_linearly_interpolates_between_colors` |
| [A ring should extend in both x and z](../features/patterns.feature#L93) | `spec::patterns::line_93_a_ring_should_extend_in_both_x_and_z` |
| [Checkers should repeat in x](../features/patterns.feature#L101) | `spec::patterns::line_101_checkers_should_repeat_in_x` |
| [Checkers should repeat in y](../features/patterns.feature#L107) | `spec::patterns::line_107_checkers_should_repeat_in_y` |
| [Checkers should repeat in z](../features/patterns.feature#L113) | `spec::patterns::line_113_checkers_should_repeat_in_z` |

## planes

Source SHA-256 `7a0e8ec8b7d68a61beb157f92dde9e677a6b52d87821626f9024da62d926dc3e`

| Source | Executable case |
|---|---|
| [The normal of a plane is constant everywhere](../features/planes.feature#L3) | `spec::planes::line_3_the_normal_of_a_plane_is_constant_everywhere` |
| [Intersect with a ray parallel to the plane](../features/planes.feature#L12) | `spec::planes::line_12_intersect_with_a_ray_parallel_to_the_plane` |
| [Intersect with a coplanar ray](../features/planes.feature#L18) | `spec::planes::line_18_intersect_with_a_coplanar_ray` |
| [A ray intersecting a plane from above](../features/planes.feature#L24) | `spec::planes::line_24_a_ray_intersecting_a_plane_from_above` |
| [A ray intersecting a plane from below](../features/planes.feature#L32) | `spec::planes::line_32_a_ray_intersecting_a_plane_from_below` |

## rays

Source SHA-256 `9faa9535421e518e2f9d05c06fb6e2907ff3f603b37c7772f618bc5332ed568f`

| Source | Executable case |
|---|---|
| [Creating and querying a ray](../features/rays.feature#L3) | `spec::rays::line_3_creating_and_querying_a_ray` |
| [Computing a point from a distance](../features/rays.feature#L10) | `spec::rays::line_10_computing_a_point_from_a_distance` |
| [Translating a ray](../features/rays.feature#L17) | `spec::rays::line_17_translating_a_ray` |
| [Scaling a ray](../features/rays.feature#L24) | `spec::rays::line_24_scaling_a_ray` |

## shapes

Source SHA-256 `bea1068ef7e3fe60af6cb93c72a6504aa2439ba68c016b378192159b946d80e9`

| Source | Executable case |
|---|---|
| [The default transformation](../features/shapes.feature#L3) | `spec::shapes::line_3_the_default_transformation` |
| [Assigning a transformation](../features/shapes.feature#L7) | `spec::shapes::line_7_assigning_a_transformation` |
| [The default material](../features/shapes.feature#L12) | `spec::shapes::line_12_the_default_material` |
| [Assigning a material](../features/shapes.feature#L17) | `spec::shapes::line_17_assigning_a_material` |
| [Intersecting a scaled shape with a ray](../features/shapes.feature#L24) | `spec::shapes::line_24_intersecting_a_scaled_shape_with_a_ray` |
| [Intersecting a translated shape with a ray](../features/shapes.feature#L32) | `spec::shapes::line_32_intersecting_a_translated_shape_with_a_ray` |
| [Computing the normal on a translated shape](../features/shapes.feature#L40) | `spec::shapes::line_40_computing_the_normal_on_a_translated_shape` |
| [Computing the normal on a transformed shape](../features/shapes.feature#L46) | `spec::shapes::line_46_computing_the_normal_on_a_transformed_shape` |
| [A shape has a parent attribute](../features/shapes.feature#L53) | `spec::shapes::line_53_a_shape_has_a_parent_attribute` |
| [Converting a point from world to object space](../features/shapes.feature#L57) | `spec::shapes::line_57_converting_a_point_from_world_to_object_space` |
| [Converting a normal from object to world space](../features/shapes.feature#L69) | `spec::shapes::line_69_converting_a_normal_from_object_to_world_space` |
| [Finding the normal on a child object](../features/shapes.feature#L81) | `spec::shapes::line_81_finding_the_normal_on_a_child_object` |

## smooth-triangles

Source SHA-256 `4fe897b02474720561ae047aaff74663754af3904f5c4b37405e5bc966d19953`

| Source | Executable case |
|---|---|
| [Constructing a smooth triangle](../features/smooth-triangles.feature#L12) | `spec::smooth_triangles::line_12_constructing_a_smooth_triangle` |
| [An intersection with a smooth triangle stores u/v](../features/smooth-triangles.feature#L20) | `spec::smooth_triangles::line_20_an_intersection_with_a_smooth_triangle_stores_u_v` |
| [A smooth triangle uses u/v to interpolate the normal](../features/smooth-triangles.feature#L26) | `spec::smooth_triangles::line_26_a_smooth_triangle_uses_u_v_to_interpolate_the_normal` |
| [Preparing the normal on a smooth triangle](../features/smooth-triangles.feature#L31) | `spec::smooth_triangles::line_31_preparing_the_normal_on_a_smooth_triangle` |

## spheres

Source SHA-256 `ad506656b8184d45ff1c5ea0f164fe8d3d5609f66b5d3e07d447499177f2ea46`

| Source | Executable case |
|---|---|
| [A ray intersects a sphere at two points](../features/spheres.feature#L3) | `spec::spheres::line_3_a_ray_intersects_a_sphere_at_two_points` |
| [A ray intersects a sphere at a tangent](../features/spheres.feature#L11) | `spec::spheres::line_11_a_ray_intersects_a_sphere_at_a_tangent` |
| [A ray misses a sphere](../features/spheres.feature#L19) | `spec::spheres::line_19_a_ray_misses_a_sphere` |
| [A ray originates inside a sphere](../features/spheres.feature#L25) | `spec::spheres::line_25_a_ray_originates_inside_a_sphere` |
| [A sphere is behind a ray](../features/spheres.feature#L33) | `spec::spheres::line_33_a_sphere_is_behind_a_ray` |
| [Intersect sets the object on the intersection](../features/spheres.feature#L41) | `spec::spheres::line_41_intersect_sets_the_object_on_the_intersection` |
| [A sphere's default transformation](../features/spheres.feature#L49) | `spec::spheres::line_49_a_sphere_s_default_transformation` |
| [Changing a sphere's transformation](../features/spheres.feature#L53) | `spec::spheres::line_53_changing_a_sphere_s_transformation` |
| [The normal on a sphere at a point on the x axis](../features/spheres.feature#L75) | `spec::spheres::line_75_the_normal_on_a_sphere_at_a_point_on_the_x_axis` |
| [The normal on a sphere at a point on the y axis](../features/spheres.feature#L80) | `spec::spheres::line_80_the_normal_on_a_sphere_at_a_point_on_the_y_axis` |
| [The normal on a sphere at a point on the z axis](../features/spheres.feature#L85) | `spec::spheres::line_85_the_normal_on_a_sphere_at_a_point_on_the_z_axis` |
| [The normal on a sphere at a nonaxial point](../features/spheres.feature#L90) | `spec::spheres::line_90_the_normal_on_a_sphere_at_a_nonaxial_point` |
| [The normal is a normalized vector](../features/spheres.feature#L95) | `spec::spheres::line_95_the_normal_is_a_normalized_vector` |
| [A sphere has a default material](../features/spheres.feature#L113) | `spec::spheres::line_113_a_sphere_has_a_default_material` |
| [A sphere may be assigned a material](../features/spheres.feature#L118) | `spec::spheres::line_118_a_sphere_may_be_assigned_a_material` |
| [A helper for producing a sphere with a glassy material](../features/spheres.feature#L125) | `spec::spheres::line_125_a_helper_for_producing_a_sphere_with_a_glassy_material` |

## transformations

Source SHA-256 `270776923393f551322d60dd8df4168eed2698f9bc9c66660f1f604d859d4a24`

| Source | Executable case |
|---|---|
| [Multiplying by a translation matrix](../features/transformations.feature#L3) | `spec::transformations::line_3_multiplying_by_a_translation_matrix` |
| [Multiplying by the inverse of a translation matrix](../features/transformations.feature#L8) | `spec::transformations::line_8_multiplying_by_the_inverse_of_a_translation_matrix` |
| [Translation does not affect vectors](../features/transformations.feature#L14) | `spec::transformations::line_14_translation_does_not_affect_vectors` |
| [A scaling matrix applied to a point](../features/transformations.feature#L19) | `spec::transformations::line_19_a_scaling_matrix_applied_to_a_point` |
| [A scaling matrix applied to a vector](../features/transformations.feature#L24) | `spec::transformations::line_24_a_scaling_matrix_applied_to_a_vector` |
| [Multiplying by the inverse of a scaling matrix](../features/transformations.feature#L29) | `spec::transformations::line_29_multiplying_by_the_inverse_of_a_scaling_matrix` |
| [Reflection is scaling by a negative value](../features/transformations.feature#L35) | `spec::transformations::line_35_reflection_is_scaling_by_a_negative_value` |
| [Rotating a point around the x axis](../features/transformations.feature#L40) | `spec::transformations::line_40_rotating_a_point_around_the_x_axis` |
| [The inverse of an x-rotation rotates in the opposite direction](../features/transformations.feature#L47) | `spec::transformations::line_47_the_inverse_of_an_x_rotation_rotates_in_the_opposite_direction` |
| [Rotating a point around the y axis](../features/transformations.feature#L53) | `spec::transformations::line_53_rotating_a_point_around_the_y_axis` |
| [Rotating a point around the z axis](../features/transformations.feature#L60) | `spec::transformations::line_60_rotating_a_point_around_the_z_axis` |
| [A shearing transformation moves x in proportion to y](../features/transformations.feature#L67) | `spec::transformations::line_67_a_shearing_transformation_moves_x_in_proportion_to_y` |
| [A shearing transformation moves x in proportion to z](../features/transformations.feature#L72) | `spec::transformations::line_72_a_shearing_transformation_moves_x_in_proportion_to_z` |
| [A shearing transformation moves y in proportion to x](../features/transformations.feature#L77) | `spec::transformations::line_77_a_shearing_transformation_moves_y_in_proportion_to_x` |
| [A shearing transformation moves y in proportion to z](../features/transformations.feature#L82) | `spec::transformations::line_82_a_shearing_transformation_moves_y_in_proportion_to_z` |
| [A shearing transformation moves z in proportion to x](../features/transformations.feature#L87) | `spec::transformations::line_87_a_shearing_transformation_moves_z_in_proportion_to_x` |
| [A shearing transformation moves z in proportion to y](../features/transformations.feature#L92) | `spec::transformations::line_92_a_shearing_transformation_moves_z_in_proportion_to_y` |
| [Individual transformations are applied in sequence](../features/transformations.feature#L97) | `spec::transformations::line_97_individual_transformations_are_applied_in_sequence` |
| [Chained transformations must be applied in reverse order](../features/transformations.feature#L112) | `spec::transformations::line_112_chained_transformations_must_be_applied_in_reverse_order` |
| [The transformation matrix for the default orientation](../features/transformations.feature#L120) | `spec::transformations::line_120_the_transformation_matrix_for_the_default_orientation` |
| [A view transformation matrix looking in positive z direction](../features/transformations.feature#L127) | `spec::transformations::line_127_a_view_transformation_matrix_looking_in_positive_z_direction` |
| [The view transformation moves the world](../features/transformations.feature#L134) | `spec::transformations::line_134_the_view_transformation_moves_the_world` |
| [An arbitrary view transformation](../features/transformations.feature#L141) | `spec::transformations::line_141_an_arbitrary_view_transformation` |

## triangles

Source SHA-256 `4d61dc436edade70409acf38611c61086208df55fd328b263c842e0ff8b2e52f`

| Source | Executable case |
|---|---|
| [Constructing a triangle](../features/triangles.feature#L3) | `spec::triangles::line_3_constructing_a_triangle` |
| [Intersecting a ray parallel to the triangle](../features/triangles.feature#L15) | `spec::triangles::line_15_intersecting_a_ray_parallel_to_the_triangle` |
| [A ray misses the p1-p3 edge](../features/triangles.feature#L21) | `spec::triangles::line_21_a_ray_misses_the_p1_p3_edge` |
| [A ray misses the p1-p2 edge](../features/triangles.feature#L27) | `spec::triangles::line_27_a_ray_misses_the_p1_p2_edge` |
| [A ray misses the p2-p3 edge](../features/triangles.feature#L33) | `spec::triangles::line_33_a_ray_misses_the_p2_p3_edge` |
| [A ray strikes a triangle](../features/triangles.feature#L39) | `spec::triangles::line_39_a_ray_strikes_a_triangle` |
| [Finding the normal on a triangle](../features/triangles.feature#L46) | `spec::triangles::line_46_finding_the_normal_on_a_triangle` |

## tuples

Source SHA-256 `4bbff785dbcf96ad15b7060a3b607f73eac214c4be05d25a004b4292d901ac05`

| Source | Executable case |
|---|---|
| [A tuple with w=1.0 is a point](../features/tuples.feature#L3) | `spec::tuples::line_3_a_tuple_with_w_1_0_is_a_point` |
| [A tuple with w=0 is a vector](../features/tuples.feature#L12) | `spec::tuples::line_12_a_tuple_with_w_0_is_a_vector` |
| [point() creates tuples with w=1](../features/tuples.feature#L21) | `spec::tuples::line_21_point_creates_tuples_with_w_1` |
| [vector() creates tuples with w=0](../features/tuples.feature#L25) | `spec::tuples::line_25_vector_creates_tuples_with_w_0` |
| [Adding two tuples](../features/tuples.feature#L29) | `spec::tuples::line_29_adding_two_tuples` |
| [Subtracting two points](../features/tuples.feature#L34) | `spec::tuples::line_34_subtracting_two_points` |
| [Subtracting a vector from a point](../features/tuples.feature#L39) | `spec::tuples::line_39_subtracting_a_vector_from_a_point` |
| [Subtracting two vectors](../features/tuples.feature#L44) | `spec::tuples::line_44_subtracting_two_vectors` |
| [Subtracting a vector from the zero vector](../features/tuples.feature#L49) | `spec::tuples::line_49_subtracting_a_vector_from_the_zero_vector` |
| [Negating a tuple](../features/tuples.feature#L54) | `spec::tuples::line_54_negating_a_tuple` |
| [Multiplying a tuple by a scalar](../features/tuples.feature#L58) | `spec::tuples::line_58_multiplying_a_tuple_by_a_scalar` |
| [Multiplying a tuple by a fraction](../features/tuples.feature#L62) | `spec::tuples::line_62_multiplying_a_tuple_by_a_fraction` |
| [Dividing a tuple by a scalar](../features/tuples.feature#L66) | `spec::tuples::line_66_dividing_a_tuple_by_a_scalar` |
| [Computing the magnitude of vector(1, 0, 0)](../features/tuples.feature#L70) | `spec::tuples::line_70_computing_the_magnitude_of_vector_1_0_0` |
| [Computing the magnitude of vector(0, 1, 0)](../features/tuples.feature#L74) | `spec::tuples::line_74_computing_the_magnitude_of_vector_0_1_0` |
| [Computing the magnitude of vector(0, 0, 1)](../features/tuples.feature#L78) | `spec::tuples::line_78_computing_the_magnitude_of_vector_0_0_1` |
| [Computing the magnitude of vector(1, 2, 3)](../features/tuples.feature#L82) | `spec::tuples::line_82_computing_the_magnitude_of_vector_1_2_3` |
| [Computing the magnitude of vector(-1, -2, -3)](../features/tuples.feature#L86) | `spec::tuples::line_86_computing_the_magnitude_of_vector_1_2_3` |
| [Normalizing vector(4, 0, 0) gives (1, 0, 0)](../features/tuples.feature#L90) | `spec::tuples::line_90_normalizing_vector_4_0_0_gives_1_0_0` |
| [Normalizing vector(1, 2, 3)](../features/tuples.feature#L94) | `spec::tuples::line_94_normalizing_vector_1_2_3` |
| [The magnitude of a normalized vector](../features/tuples.feature#L99) | `spec::tuples::line_99_the_magnitude_of_a_normalized_vector` |
| [The dot product of two tuples](../features/tuples.feature#L104) | `spec::tuples::line_104_the_dot_product_of_two_tuples` |
| [The cross product of two vectors](../features/tuples.feature#L109) | `spec::tuples::line_109_the_cross_product_of_two_vectors` |
| [Colors are (red, green, blue) tuples](../features/tuples.feature#L115) | `spec::tuples::line_115_colors_are_red_green_blue_tuples` |
| [Adding colors](../features/tuples.feature#L121) | `spec::tuples::line_121_adding_colors` |
| [Subtracting colors](../features/tuples.feature#L126) | `spec::tuples::line_126_subtracting_colors` |
| [Multiplying a color by a scalar](../features/tuples.feature#L131) | `spec::tuples::line_131_multiplying_a_color_by_a_scalar` |
| [Multiplying colors](../features/tuples.feature#L135) | `spec::tuples::line_135_multiplying_colors` |
| [Reflecting a vector approaching at 45°](../features/tuples.feature#L140) | `spec::tuples::line_140_reflecting_a_vector_approaching_at_45` |
| [Reflecting a vector off a slanted surface](../features/tuples.feature#L146) | `spec::tuples::line_146_reflecting_a_vector_off_a_slanted_surface` |

## world

Source SHA-256 `a2488fd18474395176ff83ca9f94170d5e8cfa590a6c0cabd5c5f3710cb1f519`

| Source | Executable case |
|---|---|
| [Creating a world](../features/world.feature#L3) | `spec::world::line_3_creating_a_world` |
| [The default world](../features/world.feature#L8) | `spec::world::line_8_the_default_world` |
| [Intersect a world with a ray](../features/world.feature#L21) | `spec::world::line_21_intersect_a_world_with_a_ray` |
| [Shading an intersection](../features/world.feature#L31) | `spec::world::line_31_shading_an_intersection` |
| [Shading an intersection from the inside](../features/world.feature#L40) | `spec::world::line_40_shading_an_intersection_from_the_inside` |
| [The color when a ray misses](../features/world.feature#L50) | `spec::world::line_50_the_color_when_a_ray_misses` |
| [The color when a ray hits](../features/world.feature#L56) | `spec::world::line_56_the_color_when_a_ray_hits` |
| [The color with an intersection behind the ray](../features/world.feature#L62) | `spec::world::line_62_the_color_with_an_intersection_behind_the_ray` |
| [There is no shadow when nothing is collinear with point and light](../features/world.feature#L72) | `spec::world::line_72_there_is_no_shadow_when_nothing_is_collinear_with_point_and_light` |
| [The shadow when an object is between the point and the light](../features/world.feature#L77) | `spec::world::line_77_the_shadow_when_an_object_is_between_the_point_and_the_light` |
| [There is no shadow when an object is behind the light](../features/world.feature#L82) | `spec::world::line_82_there_is_no_shadow_when_an_object_is_behind_the_light` |
| [There is no shadow when an object is behind the point](../features/world.feature#L87) | `spec::world::line_87_there_is_no_shadow_when_an_object_is_behind_the_point` |
| [shade_hit() is given an intersection in shadow](../features/world.feature#L92) | `spec::world::line_92_shade_hit_is_given_an_intersection_in_shadow` |
| [The reflected color for a nonreflective material](../features/world.feature#L106) | `spec::world::line_106_the_reflected_color_for_a_nonreflective_material` |
| [The reflected color for a reflective material](../features/world.feature#L116) | `spec::world::line_116_the_reflected_color_for_a_reflective_material` |
| [shade_hit() with a reflective material](../features/world.feature#L128) | `spec::world::line_128_shade_hit_with_a_reflective_material` |
| [color_at() with mutually reflective surfaces](../features/world.feature#L140) | `spec::world::line_140_color_at_with_mutually_reflective_surfaces` |
| [The reflected color at the maximum recursive depth](../features/world.feature#L154) | `spec::world::line_154_the_reflected_color_at_the_maximum_recursive_depth` |
| [The refracted color with an opaque surface](../features/world.feature#L166) | `spec::world::line_166_the_refracted_color_with_an_opaque_surface` |
| [The refracted color at the maximum recursive depth](../features/world.feature#L175) | `spec::world::line_175_the_refracted_color_at_the_maximum_recursive_depth` |
| [The refracted color under total internal reflection](../features/world.feature#L187) | `spec::world::line_187_the_refracted_color_under_total_internal_reflection` |
| [The refracted color with a refracted ray](../features/world.feature#L201) | `spec::world::line_201_the_refracted_color_with_a_refracted_ray` |
| [shade_hit() with a transparent material](../features/world.feature#L217) | `spec::world::line_217_shade_hit_with_a_transparent_material` |
| [shade_hit() with a reflective, transparent material](../features/world.feature#L235) | `spec::world::line_235_shade_hit_with_a_reflective_transparent_material` |
