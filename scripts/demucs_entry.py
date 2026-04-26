import sys
import multiprocessing
from pathlib import Path

if __name__ == "__main__":
    multiprocessing.freeze_support()


def patch_torch_checkpoint_loading() -> None:
    """Demucs 4.0.1 checkpoints require trusted pickle loading on Torch 2.6+."""
    try:
        import torch
    except ImportError:
        return

    original_load = torch.load

    def load_with_demucs_default(*args, **kwargs):
        if "weights_only" not in kwargs and args:
            models_path = bundled_models_path()
            try:
                checkpoint_path = Path(args[0]).resolve()
                trusted_root = models_path.resolve() if models_path else None
            except TypeError:
                trusted_root = None

            if trusted_root and checkpoint_path.is_relative_to(trusted_root):
                kwargs["weights_only"] = False

        return original_load(*args, **kwargs)

    torch.load = load_with_demucs_default


def bundled_models_path() -> Path | None:
    candidates = [
        Path(getattr(sys, "_MEIPASS", Path(__file__).resolve().parent.parent)) / "models",
        Path(__file__).resolve().parent.parent / "models",
    ]
    for candidate in candidates:
        if candidate.is_dir():
            return candidate
    return None


def add_default_model_repo() -> None:
    if "--repo" in sys.argv:
        return

    models_path = bundled_models_path()
    if models_path is not None:
        sys.argv[1:1] = ["--repo", str(models_path)]


patch_torch_checkpoint_loading()
add_default_model_repo()

from demucs.separate import main

if __name__ == '__main__':
    sys.exit(main())
