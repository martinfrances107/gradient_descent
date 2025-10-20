
set title "Convergence over time"
set xlabel "iterations"
set ylabel "f(x)"
set logscale x 10
plot "lr0_1.csv" using 1:3 with lines, \
     "lr0_01.csv" using 1:3 with lines, \
     "lr0_001.csv" using 1:3 with lines