typedef double v2d __attribute__((vector_size(16)));
v2d f(v2d t, v2d q) { return (-t * q) / (v2d){6.0, 20.0}; }
