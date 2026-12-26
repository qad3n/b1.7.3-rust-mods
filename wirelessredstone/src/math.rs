use std::f64::consts::PI;

pub(crate) fn wrapAngle(mut angle: f64) -> f64
{
    while angle < -PI
    {
        angle += PI * 2.0;
    }

    while angle >= PI
    {
        angle -= PI * 2.0;
    }

    angle
}
