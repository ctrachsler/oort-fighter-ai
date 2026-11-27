# Oort Fighter AI – Duel

An autonomous fighter AI written in Rust for [Oort](https://oort.rs), a space-combat programming game where ships are controlled entirely by code. This bot is built for the **fighter duel** scenario: one fighter against one enemy fighter, each able to launch guided missiles.

## Features

**Predictive aiming**
- Estimates where the target will be when the bullet arrives, by iteratively refining the bullet's flight time (10 iterations).
- Fires only when the ship is aligned within ~3° of the predicted position.
- Also used to shoot down incoming enemy missiles.

**Guided missiles with a radio data link**
- When the fighter sees the enemy, it broadcasts the enemy's position and velocity on a radio channel and launches a missile.
- Missiles steer using this data link first, and fall back on their own radar if no message is received.
- Guidance thrusts at full power toward the target while cancelling the target's lateral relative velocity (computed with a dot product), then detonates within 20 m.

**Radar search and tracking**
- Tracking: the radar locks onto the contact, with a beam width that adapts to distance (narrow when far, wide when close, to spot incoming missiles early).
- Search: when nothing is in sight, the radar sweeps around the ship with a narrow beam for long range.

**Movement and evasion**
- Closes in on the enemy fighter until reaching the desired engagement distance (1000 m), but never moves toward missiles.
- Constantly strafes sideways, switching direction every 2 seconds to stay unpredictable.

## How to run

1. Open [oort.rs](https://oort.rs) and select the **Fighter Duel** scenario.
2. Replace the editor content with the code from `Bot_Fighter_Duel.rs`.
3. Press **Execute** to watch the fight.

## Tech

Rust · [oort_api](https://docs.rs/oort_api)
