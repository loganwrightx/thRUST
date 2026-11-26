# thRUST

The scope and goal of this project is to accurately simulate flight paths of rockets from earth's surface.

# Project Planning and Tracking

## Design Requirements

Aside from the obvious physical 

### Environment Dynamics

| Feature | Short Description | Resource(s)/Link(s) | Status |
| :-----: | :---------------- | :------------------ | :----: |
| WGS84 | 1984 ellipsoidal model of earth supporting both lla and ecef coordinates; includes conversion functionality between coordinate systems | - | Not Implented |
| EGM2008 | 2008 gravitational model of earth given the non-uniform mass distribution on the planet, fit to measured gravitational effects and altitude variation from the ellipsoidal model | - | Not Implemented |
| WMM2025 | Most recent model of earth's magnetic field everywhere to generate magnetometer readings | [NOAA WMM 2025 Data](https://www.ncei.noaa.gov/products/world-magnetic-model) | Not Implemented |
| (Simplified) NASA Earth Atmospheric Model | Earth's simplified atmospheric model; lacks dependence on coordinates among other things | [NASA Earth Atmospheric Model (Metric Units)](https://www.grc.nasa.gov/www/k-12/airplane/atmosmet.html) | Not Implemented |
| Elastic Ground Collisions | When vehicle impacts the ground, collisions will be elastic with a configurable damping factor | - | Not Implemented |

### Vehicle Dynamics

| Feature | Short Description | Resource(s)/Link(s) | Status |
| :-----: | :---------------- | :------------------ | :----: |
| Variable Mass | Vehicle burns fuel in flight which changes flight behavior; center of mass and mass moment of inertia change accordingly | - | Not Implemented |
| Custom Thrust Curve | Ability to load custom thrust curve data to fit a piece-wise function to it | - | Not Implemented |
| Custom Drag Coefficient Table | Used for aerodynamic effects like drag and lift forces, as well as shockwave-induced effects from supersonic flow | - | Not Implemented |
| Thrust Vector Control | Allows vehicle to control attitude and position by gimbaling the engines | - | Not Implemented |
| Throttle Control | Ability to manipulate the throttle on the engine(s) in flight | - | Not Implemented |
| Grid Fin/Aerodynamic Surface Controls | Ability to modify vehicle attitude by manipulating aerodynamic flow over vehicle surfaces | - | Not Implemented |
| Flight Computer Logic | Simulate the decisions and timing that a real flight computer would perform; use the results to control the vehicle and log the flight | - | Not Implemented |

### Flight Computer Emulation

| Feature | Short Description | Resource(s)/Link(s) | Status |
| :-----: | :---------------- | :------------------ | :----: |
| Extended Kalman Filter (EKF) | Combines noisy simulated sensor data to estimate the state of the rocket at all points in time during flight | - | Not Implemented |
| LQR Control System | A loss-minimization approach to find optimal control inputs for a given target state; useful for a high-parameter system where multiple control inputs impact the overall state; each input maps to changes in throttle, control angles, and more | - | Not Implemented |
| Flight Data Logging | Simple logging task to write files for review | - | Not Implemented |
| Communication System/Telemetry Stream | Maintains communications with a ground station (TCP) and transmits telemetry (UDP) to multiple listeners; responds to operator input for mission adjustments in flight | - | Not Implemented |
| Automatic State Detection and Handling | Using a state machine and estimates from the EKF, assumes vehicle operating mode to drive behavior | - | Not Implemented |