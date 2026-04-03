/// # Neural Network Kata -- Solution
///
/// Building blocks of a simple neural network.

use kata_harness::run_tests;

fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

fn sigmoid_derivative(x: f64) -> f64 {
    let s = sigmoid(x);
    s * (1.0 - s)
}

fn forward(inputs: &[f64], weights: &[f64], bias: f64) -> f64 {
    assert_eq!(inputs.len(), weights.len());
    let weighted_sum: f64 = inputs.iter().zip(weights.iter()).map(|(i, w)| i * w).sum();
    sigmoid(weighted_sum + bias)
}

fn mse_loss(predictions: &[f64], targets: &[f64]) -> f64 {
    assert_eq!(predictions.len(), targets.len());
    let n = predictions.len() as f64;
    predictions
        .iter()
        .zip(targets.iter())
        .map(|(p, t)| (p - t).powi(2))
        .sum::<f64>()
        / n
}

fn linear_regression_step(
    x: &[f64],
    y: &[f64],
    weight: f64,
    bias: f64,
    lr: f64,
) -> (f64, f64) {
    assert_eq!(x.len(), y.len());
    let n = x.len() as f64;

    let mut dw = 0.0;
    let mut db = 0.0;
    for i in 0..x.len() {
        let pred = weight * x[i] + bias;
        let error = y[i] - pred;
        dw += x[i] * error;
        db += error;
    }
    dw *= -2.0 / n;
    db *= -2.0 / n;

    (weight - lr * dw, bias - lr * db)
}

fn approx_eq(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

// --- Tests ---

run_tests! {
    "Neural Network",

    "sigmoid at zero" => {
        assert!(approx_eq(sigmoid(0.0), 0.5));
    },

    "sigmoid at large positive and negative" => {
        assert!(sigmoid(10.0) > 0.999);
        assert!(sigmoid(-10.0) < 0.001);
    },

    "sigmoid_derivative at zero" => {
        assert!(approx_eq(sigmoid_derivative(0.0), 0.25));
    },

    "sigmoid_derivative at extremes is near zero" => {
        assert!(sigmoid_derivative(10.0) < 0.001);
        assert!(sigmoid_derivative(-10.0) < 0.001);
    },

    "forward pass computation" => {
        let result = forward(&[1.0, 2.0], &[0.5, 0.5], 0.0);
        assert!(approx_eq(result, sigmoid(1.5)));
    },

    "mse_loss perfect predictions" => {
        let preds = vec![1.0, 2.0, 3.0];
        let targets = vec![1.0, 2.0, 3.0];
        assert!(approx_eq(mse_loss(&preds, &targets), 0.0));
    },

    "mse_loss known values" => {
        let preds = vec![1.0, 2.0, 3.0];
        let targets = vec![1.5, 2.5, 3.5];
        assert!(approx_eq(mse_loss(&preds, &targets), 0.25));
    },

    "gradient descent step decreases loss" => {
        let x = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let y = vec![3.0, 5.0, 7.0, 9.0, 11.0];

        let w0 = 0.0;
        let b0 = 0.0;
        let lr = 0.01;

        let preds_before: Vec<f64> = x.iter().map(|xi| w0 * xi + b0).collect();
        let loss_before = mse_loss(&preds_before, &y);

        let (w1, b1) = linear_regression_step(&x, &y, w0, b0, lr);

        let preds_after: Vec<f64> = x.iter().map(|xi| w1 * xi + b1).collect();
        let loss_after = mse_loss(&preds_after, &y);

        assert!(loss_after < loss_before, "loss should decrease after gradient step");
    },
}
