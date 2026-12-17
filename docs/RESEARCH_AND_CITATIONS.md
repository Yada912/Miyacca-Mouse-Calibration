# Research & Citations

Miyacca Mouse Calibration separates **Layer 1 (Surface Compensation)** from **Layer 2 (Motion Styles)** based on peer-reviewed Human-Computer Interaction (HCI), motor-control, and accessibility research.

---

## 1. Speed-Adaptive Jitter & Tremor Filtering (1€ Filter)

> **Casiez, G., Roussel, N., & Vogel, D. (2012).** *1€ Filter: A Simple Speed-Based Low-Pass Filter for Noisy Input in Interactive Systems.* Proceedings of the SIGCHI Conference on Human Factors in Computing Systems (CHI '12), pp. 2527–2530. ACM.  
> DOI: [10.1145/2207676.2208639](https://doi.org/10.1145/2207676.2208639)

- **How Miyacca uses it:** `OneEuroFilter` in [`crates/miyacca-core/src/filter.rs`](../crates/miyacca-core/src/filter.rs) lowers its cutoff frequency (`min_cutoff`) at low speeds to suppress surface micro-jitter and hand tremor, while raising cutoff proportionally with velocity (`beta * |dx/dt|`) so fast sweeps have near-zero lag.

---

## 2. Control-Display Gain & Bounded Pointer Acceleration

> **Casiez, G., Vogel, D., Balakrishnan, R., & Cockburn, A. (2008).** *The Impact of Control-Display Gain on User Performance in Pointing Tasks.* Human–Computer Interaction, 23(3), 215–250.  
> DOI: [10.1080/07370020802278163](https://doi.org/10.1080/07370020802278163)

- **How Miyacca uses it:** Informs our `[0.2, 5.0]` safe gain bounds and the **Ergonomic Wrist Saver** `MotionStyle` (`ergonomic_wrist_saver()` in [`crates/miyacca-core/src/motion_style.rs`](../crates/miyacca-core/src/motion_style.rs)), which applies a smooth, bounded natural control-display gain ramp so small desks and multi-monitor workflows require less wrist excursion without losing fine-target precision.

---

## 3. Fitts's Law, Steering Law & User-Paced Calibration

> **Accot, J., & Zhai, S. (1997).** *Beyond Fitts' Law: Models for Trajectory-Based HCI Tasks.* Proceedings of the SIGCHI Conference on Human Factors in Computing Systems (CHI '97), pp. 295–302. ACM.  
> DOI: [10.1145/258549.258760](https://doi.org/10.1145/258549.258760)
>
> **MacKenzie, I. S. (1992).** *Fitts' law as a research and design tool in human-computer interaction.* Human–Computer Interaction, 7(1), 91–139.  
> DOI: [10.1207/s15327051hci0701_3](https://doi.org/10.1207/s15327051hci0701_3)
>
> **ISO 9241-411:2012** (superseding ISO 9241-9): *Ergonomics of human-system interaction — Part 411: Evaluation methods for the assessment of physical characteristics of stationary pointing devices.*

- **How Miyacca uses it:** Open-loop timer-driven dots fail Steering Law constraints because human path speed varies by tunnel width, curvature, and surface friction. Miyacca pairs **Reach-to-Advance with Dwell Lock** (discrete Point Snap and 8-Way Star targets wait until reached and held) with **User-Paced Rubber-Band Steering** on continuous paths (slowing/pausing when outside tether radius), preceded by a **3-2-1 countdown**.

---

## 3b. Savitzky-Golay Derivatives & Corrective Submovements

> **Savitzky, A., & Golay, M. J. E. (1964).** *Smoothing and Differentiation of Data by Simplified Least Squares Procedures.* Analytical Chemistry, 36(8), 1627–1639.  
> DOI: [10.1021/ac60214a047](https://doi.org/10.1021/ac60214a047)
>
> **Meyer, D. E., Abrams, R. A., Kornblum, S., Wright, C. E., & Smith, J. E. K. (1988).** *Optimality in human motor performance: Ideal control of rapid aimed movements.* Psychological Review, 95(3), 340–370.  
> DOI: [10.1037/0033-295X.95.3.340](https://doi.org/10.1037/0033-295X.95.3.340)

- **How Miyacca uses it:** [`crates/miyacca-core/src/kinematics.rs`](../crates/miyacca-core/src/kinematics.rs) evaluates exact 7-point cubic Savitzky-Golay position, velocity, acceleration, and jerk derivatives (backed by a 2-state constant-velocity Kalman filter during warmup) to distinguish genuine corrective submovements from raw frame chatter, while [`crates/miyacca-core/src/micro_drift.rs`](../crates/miyacca-core/src/micro_drift.rs) optionally monitors everyday strokes via read-only `WM_INPUT` for small runtime-only micro-drift nudges without mutating saved profiles.

---

## 4. Assistive Tremor Filtering & Motor Accessibility

> **Wobbrock, J. O., & Gajos, K. Z. (2008).** *Goal crossing with mice and trackballs for people with motor impairments: Performance, submovements, and design directions.* ACM Transactions on Accessible Computing (TACCESS), 1(1), Article 4.  
> DOI: [10.1145/1361203.1361207](https://doi.org/10.1145/1361203.1361207)
>
> **Feys, P., Romberg, A., Ruutiainen, J., Davies-Smith, A., Jones, R., Avizzano, C. A., Bergamasco, M., & Ketelaer, P. (2001).** *Assistive technology to improve PC interaction for people with intention tremor.* Journal of Rehabilitation Research and Development, 38(2), 235–243.

- **How Miyacca uses it:** Forms the basis of the **Tremor & Steady-Hand Assist** `MotionStyle` (`tremor_steady_hand()`), combining resting micro-deadzone suppression, stronger low-speed 1€ damping, subtle axis snap, and bounded natural acceleration to reduce overshoot and fatigue for users experiencing essential/intention tremor or motor fatigue.

---

## 5. Kernel Input Architecture & Anti-Cheat Compliance

- **RawAccel (`rawaccel.sys`):** Signed kernel-mode mouse upper-filter driver with deterministic mathematical scaling and a 1000 ms write-rate guard ([RawAccelOfficial/rawaccel](https://github.com/RawAccelOfficial/rawaccel)).
- **Windows Raw Input (`WM_INPUT`):** Read-only hardware delta telemetry via `RegisterRawInputDevices` (`RIDEV_INPUTSINK`) without synthetic input injection during Tier 2 operation.
