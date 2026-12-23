# Kernel startup compatibility fix

- Replaced direct assignment to Jupyter Client's private `KernelManager._kernel_spec` field.
- Selected interpreters now launch through a temporary, standard kernelspec discovered with `KernelSpecManager(kernel_dirs=...)`.
- The temporary kernelspec is removed after shutdown and after failed startup.
- Failed startup cleanup now stops client channels, shuts down any partially launched kernel, and clears temporary state so the bridge can be retried.
- The bridge smoke test verifies selected-interpreter startup, execution, namespace completion, module completion, Unicode cursor offsets, exception output, and shutdown.
