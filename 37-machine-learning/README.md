# Module 37: Machine Learning

## Machine Learning From First Principles

Machine learning is about finding patterns in data automatically. Instead of
writing explicit rules ("if temperature > 100, alert"), we give the computer
examples and let it learn the rules.

At its core, ML is just **linear algebra** + **calculus** + **optimization**.

## Linear Algebra Basics

### Vectors

A vector is an ordered list of numbers. In ML, vectors represent data points:

```
Feature vector for a house:
  [1500, 3, 2, 1985]
   ^     ^  ^  ^
   sqft  beds baths year_built
```

### Matrices

A matrix is a 2D grid of numbers. In ML, matrices store datasets (rows = samples,
columns = features) and neural network weights.

```
         col0  col1  col2
row0  [  1.0   2.0   3.0 ]
row1  [  4.0   5.0   6.0 ]

Stored in row-major order: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
Access element (r, c): data[r * cols + c]
```

### Dot Product

The dot product of two vectors multiplies corresponding elements and sums:

```
[1, 2, 3] . [4, 5, 6] = 1*4 + 2*5 + 3*6 = 32
```

This is the fundamental operation in neural networks -- every neuron computes
a dot product of its inputs and weights.

### Matrix Multiplication

To multiply matrices A (m x n) and B (n x p), each element of the result
C (m x p) is a dot product of a row from A and a column from B:

```
A = [1 2]    B = [5 6]    C = [1*5+2*7  1*6+2*8] = [19 22]
    [3 4]        [7 8]        [3*5+4*7  3*6+4*8]   [43 50]
```

## Linear Regression

The simplest ML model: find a line y = wx + b that best fits data points.

```
    y
    |       *
    |     *   *
    |   * /
    | * /           <-- best fit line: y = wx + b
    |/
    +----------> x
```

"Best fit" means minimizing the **mean squared error (MSE)**:

```
MSE = (1/n) * sum( (predicted_i - actual_i)^2 )
```

## Gradient Descent

How do we find the best w and b? We use gradient descent -- walk downhill on
the loss landscape:

```
Loss
  |
  | \
  |  \
  |   \      /
  |    \    /
  |     \  /
  |      \/  <-- minimum (best parameters)
  +----------> weight

Algorithm:
  1. Start with random weight
  2. Compute loss
  3. Compute gradient (slope of loss w.r.t. weight)
  4. Update: weight -= learning_rate * gradient
  5. Repeat until loss stops decreasing
```

The **learning rate** controls step size:
- Too large: overshoot the minimum, diverge
- Too small: converge very slowly
- Just right: smooth convergence

```
Loss curve during training:

  Loss
    |****
    |    ****
    |        ****
    |            *****
    |                 ********
    |                         ************
    +-------------------------------> Epoch
```

## Neural Networks

A neural network is layers of interconnected nodes (neurons). Each neuron:
1. Takes inputs (x1, x2, ...)
2. Multiplies each by a weight (w1, w2, ...)
3. Sums them and adds a bias: z = w1*x1 + w2*x2 + ... + b
4. Applies an activation function: output = sigmoid(z)

```
Neural network with 1 hidden layer:

  Input      Hidden      Output
  Layer      Layer       Layer

  (x1) --w1--> (h1) --v1-->
       \      /             \
        \    /               (out)
         \ /                /
  (x2) --w2--> (h2) --v2-->

Each arrow is a weight. Each node computes:
  output = activation(sum(input_i * weight_i) + bias)
```

### Activation Functions

Without activation functions, stacking layers is pointless (a chain of linear
transforms is just one linear transform). Activation functions add non-linearity:

```
Sigmoid: f(x) = 1 / (1 + e^(-x))

  1.0 |          -------
      |        /
  0.5 |------/
      |    /
  0.0 |---
      +-----|-----|----->
           -2     2

Output range: (0, 1)
Derivative: f'(x) = f(x) * (1 - f(x))
```

### Forward Pass and Backpropagation

- **Forward pass**: feed input through the network, compute output
- **Loss**: compare output to expected value (MSE)
- **Backpropagation**: compute how much each weight contributed to the error
  (chain rule from calculus), then adjust weights to reduce error

This is gradient descent applied to every weight in the network simultaneously.

## Exercises

### exercises/matrix.rs

Implement a Matrix struct with core linear algebra operations:
new, from_vec, get, set, transpose, multiply, add, scale, dot_vec.

### exercises/neural_net.rs

Implement building blocks for a simple neural network:
sigmoid, sigmoid_derivative, forward pass, MSE loss, gradient descent step.
