/// # Neural Network Kata
///
/// Implement the building blocks of a simple neural network: activation
/// functions, forward pass, loss computation, and one step of gradient descent.
///
/// ## Functions to implement:
/// - `sigmoid(x: f64) -> f64` -- logistic activation: 1 / (1 + e^(-x))
/// - `sigmoid_derivative(x: f64) -> f64` -- derivative: sigmoid(x) * (1 - sigmoid(x))
/// - `forward(inputs: &[f64], weights: &[f64], bias: f64) -> f64` -- weighted sum + sigmoid
/// - `mse_loss(predictions: &[f64], targets: &[f64]) -> f64` -- mean squared error
/// - `linear_regression_step(x: &[f64], y: &[f64], weight: f64, bias: f64, lr: f64) -> (f64, f64)`
///
/// ## Hints:
/// - sigmoid: use f64::exp() for e^x
/// - forward: dot product of inputs and weights, add bias, apply sigmoid
/// - mse_loss: average of (pred - target)^2
/// - linear_regression_step: compute gradients dw and db for y = w*x + b,
///   dw = (-2/n) * sum(x_i * (y_i - pred_i))
///   db = (-2/n) * sum(y_i - pred_i)
///   then update: w -= lr * dw, b -= lr * db
///
/// ## Tests: 8

use kata_harness::run_tests;

/// Sigmoid activation function: 1 / (1 + e^(-x)).
fn sigmoid(_x: f64) -> f64 {
    // TODO: return 1.0 / (1.0 + (-x).exp())
    todo!()
}

/// Derivative of sigmoid: sigmoid(x) * (1 - sigmoid(x)).
fn sigmoid_derivative(_x: f64) -> f64 {
    // TODO: compute sigmoid(x), then return s * (1.0 - s)
    todo!()
}

/// Forward pass for a single neuron: weighted sum of inputs + bias, then sigmoid.
fn forward(_inputs: &[f64], _weights: &[f64], _bias: f64) -> f64 {
    // TODO: compute dot product of inputs and weights, add bias, apply sigmoid
    todo!()
}

/// Mean squared error loss: (1/n) * sum((pred_i - target_i)^2).
fn mse_loss(_predictions: &[f64], _targets: &[f64]) -> f64 {
    // TODO: assert same length, compute average of squared differences
    todo!()
}

/// One step of gradient descent for linear regression y = w*x + b.
/// Returns the updated (weight, bias) after one gradient step.
fn linear_regression_step(
    _x: &[f64],
    _y: &[f64],
    _weight: f64,
    _bias: f64,
    _lr: f64,
) -> (f64, f64) {
    // TODO: for each sample, compute prediction = weight * x_i + bias
    // Compute gradients:
    //   dw = (-2/n) * sum(x_i * (y_i - pred_i))
    //   db = (-2/n) * sum(y_i - pred_i)
    // Update: new_weight = weight - lr * dw, new_bias = bias - lr * db
    todo!()
}

/// Helper: check if two f64 values are approximately equal.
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
        // sigmoid(0) = 0.5, derivative = 0.5 * 0.5 = 0.25
        assert!(approx_eq(sigmoid_derivative(0.0), 0.25));
    },

    "sigmoid_derivative at extremes is near zero" => {
        assert!(sigmoid_derivative(10.0) < 0.001);
        assert!(sigmoid_derivative(-10.0) < 0.001);
    },

    "forward pass computation" => {
        // inputs=[1, 2], weights=[0.5, 0.5], bias=0
        // weighted sum = 0.5 + 1.0 = 1.5
        // sigmoid(1.5) ~= 0.8175745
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
        // errors: 0.25, 0.25, 0.25 -> mean = 0.25
        assert!(approx_eq(mse_loss(&preds, &targets), 0.25));
    },

    "gradient descent step decreases loss" => {
        // y = 2x + 1 (true relationship)
        let x = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let y = vec![3.0, 5.0, 7.0, 9.0, 11.0];

        let w0 = 0.0;
        let b0 = 0.0;
        let lr = 0.01;

        // Compute initial predictions and loss
        let preds_before: Vec<f64> = x.iter().map(|xi| w0 * xi + b0).collect();
        let loss_before = mse_loss(&preds_before, &y);

        // Take one gradient step
        let (w1, b1) = linear_regression_step(&x, &y, w0, b0, lr);

        // Compute new predictions and loss
        let preds_after: Vec<f64> = x.iter().map(|xi| w1 * xi + b1).collect();
        let loss_after = mse_loss(&preds_after, &y);

        assert!(loss_after < loss_before, "loss should decrease after gradient step");
    },
}
