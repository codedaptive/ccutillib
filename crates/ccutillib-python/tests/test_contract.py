import errno
import importlib.metadata
import inspect
import os
from pathlib import Path
import stat
import subprocess
import tempfile
import tomllib
import traceback

import ccutillib


PRODUCT = "fixture"
RAW = b'# preserve this comment\n[windows]\nshow = false\n'
SECRET = "sensitive_fixture_content"


def destination(root):
    return root / ".code-chi" / (PRODUCT + ".toml")


def cli(executable, *args):
    return subprocess.run(
        [str(executable), *map(str, args)],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=False,
    )


def raised(error_type, function, *args):
    try:
        function(*args)
    except error_type as error:
        return error
    raise AssertionError(f"expected {error_type.__name__}")


def test_metadata(_case, _executable):
    assert importlib.metadata.version("ccutillib") == "0.1.0"
    assert ccutillib.__version__ == "0.1.0"
    public_functions = {
        name for name in dir(ccutillib)
        if not name.startswith("_")
        and (inspect.isfunction(getattr(ccutillib, name))
             or inspect.isbuiltin(getattr(ccutillib, name)))
    }
    assert public_functions == {"read", "relocate"}, public_functions
    assert issubclass(ccutillib.TomlError, ValueError)
    assert issubclass(ccutillib.SourceRetainedError, OSError)


def test_read(case, executable):
    with tempfile.TemporaryDirectory(prefix="ccutillib-native-") as native_dir, tempfile.TemporaryDirectory(prefix="ccutillib-cli-") as cli_dir:
        native = Path(native_dir)
        command = Path(cli_dir)
        payloads = {
            "empty": b"",
            "malformed": (SECRET + " = [\n").encode(),
            "invalid_utf8": SECRET.encode() + b' = "\xff"\n',
        }
        if case in payloads:
            for root in (native, command):
                destination(root).parent.mkdir()
                destination(root).write_bytes(payloads[case])
        result = cli(executable, "read", command, PRODUCT)
        if case == "missing":
            assert ccutillib.read(str(native), PRODUCT) is None
            assert result.returncode == 3, result
            assert not destination(native).parent.exists()
            assert not destination(command).parent.exists()
        elif case == "empty":
            text = ccutillib.read(str(native), PRODUCT)
            assert isinstance(text, str)
            assert tomllib.loads(text) == {}
            assert result.returncode == 0, result
            assert result.stderr == b""
            assert tomllib.loads(result.stdout.decode("utf-8")) == {}
        else:
            error = raised(ccutillib.TomlError, ccutillib.read, str(native), PRODUCT)
            assert SECRET not in str(error)
            assert SECRET not in repr(error)
            assert result.returncode == 6, result
            assert result.stdout == b""
            assert SECRET.encode() not in result.stderr
            assert destination(native).read_bytes() == payloads[case]
            assert destination(command).read_bytes() == payloads[case]


def test_relocate(case, executable):
    with tempfile.TemporaryDirectory(prefix="ccutillib-native-") as native_dir, tempfile.TemporaryDirectory(prefix="ccutillib-cli-") as cli_dir:
        native = Path(native_dir)
        command = Path(cli_dir)
        for root in (native, command):
            if case != "occupied_missing":
                (root / "old.toml").write_bytes(RAW)
            if case.startswith("occupied"):
                destination(root).parent.mkdir()
                destination(root).write_bytes(b"existing = true\n")
        if case == "success":
            assert ccutillib.relocate(str(native), PRODUCT, str(native / "old.toml")) is None
            result = cli(executable, "relocate", command, PRODUCT, command / "old.toml")
            assert result.returncode == 0, result
            assert result.stdout == result.stderr == b""
            for root in (native, command):
                assert destination(root).read_bytes() == RAW
                assert not (root / "old.toml").exists()
            text = ccutillib.read(str(native), PRODUCT)
            assert isinstance(text, str)
            assert tomllib.loads(text) == {"windows": {"show": False}}
            output = cli(executable, "read", command, PRODUCT)
            assert output.returncode == 0, output
            assert tomllib.loads(output.stdout.decode("utf-8")) == {"windows": {"show": False}}
        else:
            raised(FileExistsError, ccutillib.relocate, str(native), PRODUCT, str(native / "old.toml"))
            result = cli(executable, "relocate", command, PRODUCT, command / "old.toml")
            assert result.returncode == 4, result
            assert result.stdout == b""
            for root in (native, command):
                assert destination(root).read_bytes() == b"existing = true\n"
                if case == "occupied":
                    assert (root / "old.toml").read_bytes() == RAW
                else:
                    assert not (root / "old.toml").exists()


def test_relocate_missing(_case, _executable):
    with tempfile.TemporaryDirectory(prefix="ccutillib-native-") as directory:
        root = Path(directory)
        raised(FileNotFoundError, ccutillib.relocate, str(root), PRODUCT, str(root / "missing.toml"))
        assert not destination(root).exists()


def test_source_retained(_case, _executable):
    assert hasattr(os, "geteuid") and os.geteuid() != 0, "source retention requires a non-root user"
    with tempfile.TemporaryDirectory(prefix="ccutillib-native-") as directory:
        root = Path(directory)
        source_dir = root / "source"
        source_dir.mkdir()
        source = source_dir / "old.toml"
        source.write_bytes(RAW)
        original_mode = stat.S_IMODE(source_dir.stat().st_mode)
        source_dir.chmod(0o555)
        try:
            assert source.read_bytes() == RAW
            assert not os.access(source_dir, os.W_OK), "source directory must be unwritable"
            raised(ccutillib.SourceRetainedError, ccutillib.relocate, str(root), PRODUCT, str(source))
            assert source.read_bytes() == RAW
            assert destination(root).read_bytes() == RAW
        finally:
            source_dir.chmod(original_mode)


def test_invalid_stem(case, _executable):
    with tempfile.TemporaryDirectory(prefix="ccutillib-native-") as directory:
        source = Path(directory) / "old.toml"
        source.write_bytes(RAW)
        assert type(raised(ValueError, ccutillib.read, directory, case)) is ValueError
        assert type(raised(ValueError, ccutillib.relocate, directory, case, str(source))) is ValueError
        assert source.read_bytes() == RAW
        assert not (Path(directory) / ".code-chi").exists()


def test_io_kind(_case, _executable):
    with tempfile.TemporaryDirectory(prefix="ccutillib-native-") as directory:
        path = destination(Path(directory))
        path.mkdir(parents=True)
        error = raised(OSError, ccutillib.read, directory, PRODUCT)
        assert error.errno == errno.EISDIR, error
        assert path.is_dir()


def test_arguments(case, _executable):
    with tempfile.TemporaryDirectory(prefix="ccutillib-native-") as directory:
        arguments = {
            "read_dir": (ccutillib.read, (Path(directory), PRODUCT)),
            "read_product": (ccutillib.read, (directory, b"fixture")),
            "relocate_dir": (ccutillib.relocate, (Path(directory), PRODUCT, directory)),
            "relocate_product": (ccutillib.relocate, (directory, b"fixture", directory)),
            "relocate_old": (ccutillib.relocate, (directory, PRODUCT, Path(directory))),
            "read_surrogate_dir": (ccutillib.read, ("\ud800", PRODUCT)),
            "read_surrogate_product": (ccutillib.read, (directory, "\ud800")),
            "relocate_surrogate_dir": (ccutillib.relocate, ("\ud800", PRODUCT, directory)),
            "relocate_surrogate_product": (ccutillib.relocate, (directory, "\ud800", directory)),
            "relocate_surrogate_old": (ccutillib.relocate, (directory, PRODUCT, "\ud800")),
        }
        function, args = arguments[case]
        raised(UnicodeError if "surrogate" in case else TypeError, function, *args)
        assert not (Path(directory) / ".code-chi").exists()


def main():
    executable = os.environ.get("CC_CONFIG_EXE")
    if not executable or not Path(executable).is_absolute() or not Path(executable).is_file() or not os.access(executable, os.X_OK):
        raise RuntimeError("CC_CONFIG_EXE must name an absolute executable cc-config file")
    cases = [
        (test_metadata, ["metadata"]),
        (test_read, ["missing", "empty", "malformed", "invalid_utf8"]),
        (test_relocate, ["success", "occupied", "occupied_missing"]),
        (test_relocate_missing, ["missing_source"]),
        (test_source_retained, ["unwritable_source_directory"]),
        (test_invalid_stem, ["", ".", "..", "nested/name", "bad\\name", "fixture.toml", "CON"]),
        (test_io_kind, ["directory_at_file_path"]),
        (test_arguments, [
            "read_dir", "read_product", "relocate_dir", "relocate_product", "relocate_old",
            "read_surrogate_dir", "read_surrogate_product", "relocate_surrogate_dir",
            "relocate_surrogate_product", "relocate_surrogate_old",
        ]),
    ]
    passed = 0
    failed = 0
    for function, rows in cases:
        for row in rows:
            name = f"{function.__name__}[{row!r}]"
            try:
                function(row, executable)
            except Exception:
                failed += 1
                print(f"FAIL {name}", flush=True)
                traceback.print_exc()
            else:
                passed += 1
                print(f"PASS {name}", flush=True)
    print(f"{passed} passed, {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
