
set title "Convergence of f(x) = (x-10)^2 + 10"
set xlabel "iterations"
set ylabel "f(x)"
set logscale x 10

# set term png
# set output "output.png"

plot "lr0_1.csv" using 1:3 with lines, \
     "lr0_01.csv" using 1:3 with lines, \
     "lr0_001.csv" using 1:3 with lines