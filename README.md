# thRUST: A Rust Rocket Simulator

The scope and goal of this project is to accurately simulate flight paths of rockets from earth's surface.

Design documents will be placed in the `design/` folder at the project root of this repository.

## Table of Contents

- [Development Milestones](#development-milestones-current--stage-0)
- [Project Planning and Tracking](#project-planning-and-tracking)
    - [Environment Dynamics](#environment-dynamics)
    - [Vehicle Dynamics](#vehicle-dynamics)
    - [Flight Computer Emulation](#flight-computer-emulation)
- [Software Design Notes (Personal Use)](#software-design-notes-personal-use)
    - [Structure-Of-Arrays and Algorithm Choices](#structure-of-arrays-and-algorithm-choices)
    - [How-To: Linear and Bilinear Interpolation](#how-to-linear-and-bilinear-interpolation)
- [Physics/Math Derivations and Notes (Personal Use)](#physicsmath-derivations-and-notes-personal-use)
    - [Sign Conventions](#sign-conventions)
    - [Center of Pressure - Geometric Analysis](#center-of-pressure---geometric-analysis)

## Development Milestones (Current = Stage 0, Partial Progress with Boilerplate Work)

| Boiler Plate Requirement | Description | Branch/Merge Status | Status |
| :----------------------: | :---------- | :------------------ | :----: |
| Linear Interpolation | Takes an array of 2-element arrays representing the (x, y) coordinates of a curve. The interpolator creates linear functions to approximate the curve between the points. The interpolator treats out-of-bounds regions as flat continuations of the boundaries provided by the input data (i.e. if the function is 0.0 at the minimum boundary of the domain, then any samples of the curve from below the minimum boundary also return 0.0) | Merged into `main` | Complete |
| Bilinear Interpolation | Takes a 2d grid of 3-element arrays representing the (x, y, z) coordinates of a manifold. The interpolator creates planar-estimations of the manifold by building a plane to connect the upper-left and lower-right triangles of each quadrant. Like the linear interpolator, the points sampled outside of the domain of (x, y) are treated as 0-slope continuations of the manifold height at the domain boundaries. | Merged into `main` | Complete |
| Configuration Parser | Implementation of a TOML parser using the TOML crate. Just provides boiler-plate code to add type-contrained TOML configuration files to setup and manage the simulation. For the initial implementation, it only is required to provide a function wrapper that takes a path to a TOML file and returns a Table structure which is the default loader type from the TOML crate. | Merged into `main` | Complete |
| Extend Configuration Parser and Add `thRUST.toml` Configuration File | Add custom nestes data structure to support/establish a new `thRUST.toml` format standard. The only changes from the API standpoint when using the library should be: expect a `Result<Config, Table>` from the parsing function, and the data structure `Config` is now available to access the members of a parsed `thRUST.toml` configuration file. | Merged into `main` | Complete |
| Actuator Map Table Generation Mini-Program | Create tooling-program to produce a table of actuator->gimbal angle mappings; encode geometry into transcendental nonlinear equation, then solve iteratively with an adaptive step size method until reaching desired level of convergence; solver is not for real-time implementations, so precomputation is ideal | Merged into `main` | Complete |
| Realistic Actuation From Torque Limits, Inertia, and Actuation Maps | Angular acceleration is inversely proportional to the mass-geometry (mass moment of inertia), so upper bound on torque gives realistic response; the implementation must generate smooth actuator output and shall be compared against real data; angular acceleration is modeled as immediate, endures until the maximum actuator speed is achieved in the delta direction, and returns to 0 otherwise; it is known how long it takes for the actuator to slow down, so a determined slow-down period reverses the actuator acceleration until stopped at target position | Active development on `feature/actuator-dynamics` | In Progress |

| Development Stage | Name | Description | Status |
| :---------------: | :--- | :---------- | :----: |
| 00 | Rigid-body Dynamics | Implementation of the physics of a rigid body when subjected to external forces and moments, and add simplified constant-earth-gravity, $g=9.8 m/s^2$; includes RK4 diff-eq solver | Not Implemented |
| 01 | Variable-mass and Constant-thrust Dynamics | Implementation of propulsive systems, constant-thrust simplification, and linear mass depletion (simplified center-of-mass and mass-moment-of-inertia effects only) | Not Implemented |
| 02 | Thrust Vector Capability | Give physical authority of gimbal-control of the engine(s); first demonstration of moments acting on the vehicle | Not Implemented |
| 03 | Extended Thrust Vector Configuration | Ability to add thrust vector mounts, actuation order-of-operations _or_ specify their independence, define a mapping function (nonlinear) of actuator input to gimbal angle, position, and default actuation inputs | Not Implemented |
| 04 | Nonlinear Mass and Thrust Dynamics | Implementation of nonlinear thrust, mass flow rate, and mass distribution in the vehicle using tables and linear interpolation | Not Implemented |
| 05 | Atmosphere and Drag Force | Implementation of earth's (simplified) atmospheric model, mach number calculation, and nonlinear drag coefficients using bilinear interpolation (2d) to map both mach-number and angle-of-attack to drag-coefficient; the drag coefficients will capture the extreme aerodynamic effects on the vehicle while in compressible-flow speed domains | Not Implemented |
| 06 | Drag Force Revision; Divide Drag into Lift and Axial Forces | Implementation of lift and axial drag forces on the body; requires change from single drag-coefficient table into 2 tables: lift coeffs and axial coeffs | Not Implemented |
| 07 | Grid Fin Aerodynamics | Implementation of grid fin dynamics including both mass and aerodynamic influences on the system; adds more expected drag coefficient tables (1 per unique grid fin type). Configurable parameters include: type, position, and rotation axis. Any number from 0 to N grid fins are supported (N can be 4 for now) | Not Implemented |
| 08 | WSG84 Ellipsoid Model | Refactor coordinate systems to use ECEF (cartesian) and LLA (WGS84); add rotating-earth effects in the non-inertial frame such as centrifugal and coriolis accelerations. Add simple Newtonian gravitation model (G M m / r^2) | Not Implemented |
| 09 | EGM2008 Gravitational Model | Improved implementation to replace simpified Newtonian model | Not Implemented |
| 10 | WMM2025 Magnetic Field Model | Implement magnetic field model, still simplified but better than nothing | Not Implemented |
| 11 | Flight Computer: PID Controller | First implementation of a flight computer with basic telemetry logging wired with sensor readings and very primitive PID controller using integrated gyros-only | Not Implemented |
| 12 | Flight Computer: Sensor Fusion | Full EKF implementation to combine sensor data into a full state estimation | Not Implemented |
| 13 | Flight Computer: Linear Quadratic Regulator (LQR) | LQR control system implementation replaces PID | Not Implemented |
| 14 | Flight Computer: Telemetry Networking | Implementation of the UDP streamer for the flight computer | Not Implemented |
| 15 | Flight Computer: Ground Control Networking | Implementation of the TCP subsystem dedicated for ground controls; supports the following commands: mission upload/download, destructive abort, log file retrieval, EKF/LQR gain download/upload, full system reset, and subsystem reset (individual logging, comms, guidance, navigation, and control subsystems) | Not Implemented |

## Project Planning and Tracking

#### Environment Dynamics

| Feature | Short Description | Resource(s)/Link(s) | Status |
| :-----: | :---------------- | :------------------ | :----: |
| WGS84 | 1984 ellipsoidal model of earth supporting both lla and ecef coordinates; includes conversion functionality between coordinate systems | - | Not Implented |
| EGM2008 | 2008 gravitational model of earth given the non-uniform mass distribution on the planet, fit to measured gravitational effects and altitude variation from the ellipsoidal model | - | Not Implemented |
| WMM2025 | Most recent model of earth's magnetic field everywhere to generate magnetometer readings | [NOAA WMM 2025 Data](https://www.ncei.noaa.gov/products/world-magnetic-model) | Not Implemented |
| (Simplified) NASA Earth Atmospheric Model | Earth's simplified atmospheric model; lacks dependence on coordinates among other things | [NASA Earth Atmospheric Model (Metric Units)](https://www.grc.nasa.gov/www/k-12/airplane/atmosmet.html) | Not Implemented |
| Elastic Ground Collisions | When vehicle impacts the ground, collisions will be elastic with a configurable damping factor | - | Not Implemented |

#### Vehicle Dynamics

| Feature | Short Description | Resource(s)/Link(s) | Status |
| :-----: | :---------------- | :------------------ | :----: |
| Variable Mass | Vehicle burns fuel in flight which changes flight behavior; center of mass and mass moment of inertia change accordingly | - | Not Implemented |
| Custom Thrust Curve | Ability to load custom thrust curve data to fit a piece-wise function to it | - | Not Implemented |
| Custom Drag Coefficient Table | Used for aerodynamic effects like drag and lift forces, as well as shockwave-induced effects from supersonic flow | - | Not Implemented |
| Thrust Vector Control | Allows vehicle to control attitude and position by gimbaling the engines | - | Not Implemented |
| Throttle Control | Ability to manipulate the throttle on the engine(s) in flight | - | Not Implemented |
| Grid Fin/Aerodynamic Surface Controls | Ability to modify vehicle attitude by manipulating aerodynamic flow over vehicle surfaces | - | Not Implemented |
| Flight Computer Logic | Simulate the decisions and timing that a real flight computer would perform; use the results to control the vehicle and log the flight | - | Not Implemented |

#### Flight Computer Emulation

| Feature | Short Description | Resource(s)/Link(s) | Status |
| :-----: | :---------------- | :------------------ | :----: |
| Extended Kalman Filter (EKF) | Combines noisy simulated sensor data to estimate the state of the rocket at all points in time during flight | - | Not Implemented |
| LQR Control System | A loss-minimization approach to find optimal control inputs for a given target state; useful for a high-parameter system where multiple control inputs impact the overall state; each input maps to changes in throttle, control angles, and more | - | Not Implemented |
| Flight Data Logging | Simple logging task to write files for review | - | Not Implemented |
| Communication System/Telemetry Stream | Maintains communications with a ground station (TCP) and transmits telemetry (UDP) to multiple listeners; responds to operator input for mission adjustments in flight | - | Not Implemented |
| Automatic State Detection and Handling | Using a state machine and estimates from the EKF, assumes vehicle operating mode to drive behavior | - | Not Implemented |

## Software Design Notes (Personal Use)

### Structure-Of-Arrays and Algorithm Choices

Rule \#1: Structures of arrays are preferable for efficiency over arrays of structures, although most training in math/physics treats problems as "handling and manipulating objects" which is to say we use arrays of structures in most analysis problems. It is crucial to rework the thinking process for efficieny's sake to adopt the computer-science approach of using structures of arrays to problem-solve.

Physics-first description of dynamics problems splits objects up by their states which consists of tensors quantities i.e. mass (rank-0 tensor), position (rank-1 tensor), velocity (rank-1 tensor), angular velocity (rank-1 tensor), mass moment of inertia (rank-2 tensor), etc. In addition, we also usually have yet another 4-component array representing the attitude (quaternion) of the rigid body.

Computer-science description of a dynamical state: 0th element is mass, next 3 are position, next 3 are velocity, next 3 are linear velocity, next 9 are mass moment of inertia, and last 4 are quaternion.

Rule \#2: Iterators are preferred over indexing. Where possible, do not index arrays directly, but instead iterate over the entire array to handle elements one-at-a-time.

### How-To: Linear and Bilinear Interpolation

**Linear interpolation:**

**Note:** This implementation assumes a constant step-size of x and is required for this fast method to work.

Linear interpolation is initially all about finding the slope and intercept gains from this equation, given 2 (x, y) coordinates:

$$y = m x + b$$

When the slope $m$ and y-intercept $b$ are found, they can be stored in memory for later generation of a linearized guess in the domain of $[x_{n}, x_{n+1})$.

The real challenge is about making an efficient piece-wise function that can be used to make continuous samples without the overhead of checking the domain conditions on every call.

**Solution options:**

1. Constant step size between x coordinates _and_ initial x coordinate offset:
    - If each (x, y) pair is sampled from evenly spaced x coordinates, then I can map the x value to an index. With this map, we can simply generate an integer that can be used in a match statement which is constant-time complexity. When a sample x value is provided, it is offset by the offset amount, then scaled by the step size to turn it into an integer type, then is passed through the match statement to determine the lower bound of its domain; thus we sample that x value with the respective slope and intercept.
2. Non-constant step size, but transform to be constant step size and include initial x coordinate offset:
    - Same reasoning as above, but assumes a 1-to-1 map from x-coordinate to index value can be provided such that an inverse map may also be produced. Use this map function to produce inputs for the above approach.

See example in `./examples/linear.rs` and run with `cargo run --example linear`.

**Bilinear interpolation:**

**Disclaimer:** I was informed that this is not standard bilinear interpolation, but is a variant of interpolation of a grid.

**Note:** This implementation assumes constant step-sizes in both x and y directions, although x step size can (and generally will) differ from the y step size.

Bilinear interpolation is simply an extension of the core idea behind the linear interpolation routine described above. For bilinear interpolation, instead of needing 2 (x, y) coordinates, bilinear interpolation requires 4 (x, y, z) coordinates, where z is the height of the manifold we are trying to approximate. Because the manifold is represented as a grid instead of a line, the interpolation will not produce a line, but will produce multiple planes. As we know, a plane is well-defined by only 3 data points. Since a quadrant has 4 nodes, I am choosing to split the quadrants into 2 tangent triangles such that the first triangle takes up the upper-left region of the rectangle spanning across the quadrant, and the second forms a triangular surface across the bottom-right region of the quadrant. See the diagram below:

```mermaid
quadrantChart
    title Bilinear Interpolation of Grid
    x-axis "Y Index (column) = 0" --> "Y Index (column) = 1"
    y-axis "X Index (row) = 1" --> "X Index (row) = 0"
    quadrant-1 "(x1, y1, z1)"
    quadrant-2 "(x0, y0, z0)"
    quadrant-3 "(x2, y2, z2)"
    quadrant-4 "(x3, y3, z3)"
```

**Solution options:**

A plane can be represented mathematically with $z(x, y) = Ax + By + C$, so each plane has exactly 3 weights/coefficients. To find the weights/coefficients, we need 3 equations to find the 3 unknowns. As described above, the solution looks like:

1. Sample a set of 4 points (select a quadrant)
2. Using the 4 nodes of coordinates, build 2 independent systems of equations (2 independent systems, each composed of 3 equations to find their respective 3 unknowns)
    - xyz0, xyz1, and xyz2 make up the upper-left triangular region of the quadrant
    - And xyz1, xyz2, and xyz3 make up the lower-right triangular region of the quadrant
    - The problem comes down to solving $[A] \vec{x} = \vec{b}$ where $[A]$ is the matrix depicted below made up of the coordinates, $\vec{x}$ is our set of unknown linear weights/coefficients of the curve-fit plane, and $\vec{b}$ is actually the z-coordinate vector representing the height of the manifold at each position on the grid
3. Then, with our 6 computed weights/coefficients, save them into a flat array (avoid deep arrays for efficiency)
    - To lookup the weights/coefficients in the future, we use the formula $flat_idx = (x_idx * n_cols + y_idx) * 6$ which basically says that accessing a row causes the index to increase by the number of columns, and the total index is scaled by a factor of 6 to jump every 6 coefficients through the array
    - And when we sample from the curve-fit, we will need to compute whether the sampled point was in the upper-left or lower-right quadrant; in the case that the desired sample point is in the upper-left region of the quadrant, we select the coefficients A, B, and C by indexing 0, 1, and 2. If the point is in the lower-right region of the quadrant, then we add 3 to the flat index to correct for the offset.
4. Finally, we save the flat array of all the weights/coefficients and dispose of the original data

In order for us to regenerate the full grid, we must know the constant step sizes in both the x and y directions, the starting values of both the x and y domains, and the width _or_ upper limit of both the x and y domains; the data structure for this type will save this information from the original grid prior to disposing of the grid from memory.

See example in `./examples/bilinear.rs` and run with `cargo run --example bilinear`.

## Physics/Math Derivations and Notes (Personal Use)

### Sign Conventions

- Normal vectors point outward from the surface

### Center of Pressure - Geometric Analysis

Rule \#1: Flowing fluids create pressure-differential distributions on the entire surface of the body.

Rule \#2: Positive pressure-differentials act as force-vectors applied to a differential surface pointing in the _opposite_ direction of the normal vector on the object at that point.

Rule \# 3: The solution to the center-of-pressure problem lies in finding a position vector, $\vec{r}_{le}$, such that the sum of all these differential moments across the body equals exactly $\vec{0}$.

Let $\vec{m}$ be a small moment per unit area on the geometric surface due to aerodynamic-interactions which create pressure-differentials, $\Delta p(x,y,z)$:

$$\vec{m} = -\Delta p(x,y,z) \cdot (\vec{n}(x,y,z) \times \vec{r}_{\text{le to (x,y,z)}})$$

where we have also defined:

$$\vec{r}_{\text{le to (x,y,z)}} = \vec{r}(x,y,z) - \vec{r}_{le}$$

If we want the sum of all of these small moments to add to zero, given a perfect choice of $\vec{r}_{le}$, then we get:

$$\int_S \vec{m} \,dS = \vec{0}$$

Splitting up the equation and doing some manipulation, we see:

$$\int_S \vec{m} \,dS = - \int_S \Delta p(x,y,z) \cdot (\vec{n}(x,y,z) \times (\vec{r}(x,y,z) - \vec{r}_{le})) \,dS = \vec{0}$$

$$- \int_S \Delta p(x,y,z) \cdot (\vec{n}(x,y,z) \times \vec{r}(x,y,z)) \,dS = - \int_S \Delta p(x,y,z) \cdot (\vec{n}(x,y,z) \times \vec{r}_{le}) \,dS = \vec{r}_{le} \times \left( \int_S \Delta p(x,y,z) \cdot \vec{n}(x,y,z) \,dS \right)$$

Rewriting it to swap the L.H.S. with the R.H.S., we finally get:

$$\vec{r}_{le} \times \left( \int_S \Delta p(x,y,z) \cdot \vec{n}(x,y,z) \,dS \right) = \int_S \Delta p(x,y,z) \cdot (\vec{r}(x,y,z) \times \vec{n}(x,y,z)) \,dS$$

The pressure distribution functions comes from simulation by solving the Navier-Stokes equations and finding the steady-state solutions, _or_ by testing the actual geometry in a wind tunnel and moving the mount position until the net aerodynamic moment is zero. Analytic solutions to this problem are largely impossible for the vehicles simulated in this application.