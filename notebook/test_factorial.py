# %%
import time
from math import factorial as math_factorial

import plotly.graph_objects as go

import algors.math as al


# %%
def py_naive_factorial(n: int) -> int:
    result = 1
    for i in range(2, n + 1):
        result *= i
    return result


# %%
# Benchmark across N=10..100000 (log-spaced for practicality)
def time_call(fn, n: int, repeat: int = 5) -> float:
    best = float("inf")
    for _ in range(repeat):
        t0 = time.perf_counter()
        fn(n)
        dt = time.perf_counter() - t0
        if dt < best:
            best = dt
    return best


ns = [10, 30, 100, 300, 1_000, 3_000, 10_000, 30_000, 100_000]

series = {
    "rust factorial (2exp)": [time_call(al.factorial, n) for n in ns],
    "rust naive": [time_call(al.naive_factorial, n) for n in ns],
    "python math.factorial": [time_call(math_factorial, n) for n in ns],
    "python naive": [time_call(py_naive_factorial, n) for n in ns],
}

fig = go.Figure()
for name, ys in series.items():
    fig.add_trace(go.Scatter(x=ns, y=ys, mode="lines+markers", name=name))

fig.update_layout(
    title="Factorial Runtime vs N",
    xaxis_title="N",
    yaxis_title="Time (s, best of 5)",
)
fig.update_xaxes(type="log")
fig.update_yaxes(type="log")
fig.show()
# %%
