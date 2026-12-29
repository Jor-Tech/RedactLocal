"""Build only Tesseract's PNG/PNM pipeline on Intel Macs without Homebrew bottles."""
import os
import shutil
from build import TARGET, fetch, run

# RedactLocal rasterizes every PDF itself and sends PNG to Tesseract.
# Build static libraries so the DMG needs no third-party package manager.
def build():
    root = TARGET / "intel-ocr"
    prefix = root / "install"
    notices = prefix / "licenses"
    notices.mkdir(parents=True, exist_ok=True)

    def install(repo, tag, digest, license_file, *options):
        archive = fetch(f"https://codeload.github.com/{repo}/tar.gz/refs/tags/{tag}", digest)
        name = repo.split("/")[-1]
        src, out = root / name, root / (name + "-build")
        src.mkdir(exist_ok=True)
        run("tar", "-xf", archive, "-C", src, "--strip-components=1")
        shutil.copyfile(src / license_file, notices / (name + ".txt"))
        run("cmake", "-S", src, "-B", out, "-DCMAKE_BUILD_TYPE=Release",
            f"-DCMAKE_INSTALL_PREFIX={prefix}", f"-DCMAKE_PREFIX_PATH={prefix}",
            "-DBUILD_SHARED_LIBS=OFF", *options)
        run("cmake", "--build", out, "--parallel", os.getenv("CMAKE_BUILD_PARALLEL_LEVEL", "3"))
        run("cmake", "--install", out)

    install("pnggroup/libpng", "v1.6.57",
            "4cbb7b0746edc1683c9581b373365e955133b7f1243f171b7d1535b4415dfedb",
            "LICENSE", "-DPNG_SHARED=OFF", "-DPNG_TESTS=OFF", "-DPNG_TOOLS=OFF")
    install("DanBloomberg/leptonica", "1.87.0",
            "fa2b40c5caea96d1bb93a97486262aed8731b69ce25a84a6bf5d25323e33f631",
            "leptonica-license.txt", "-DSTRICT_CONF=ON",
            f"-DPNG_LIBRARY={prefix}/lib/libpng16.a", f"-DPNG_PNG_INCLUDE_DIR={prefix}/include",
            "-DENABLE_GIF=OFF", "-DENABLE_JPEG=OFF", "-DENABLE_TIFF=OFF",
            "-DENABLE_WEBP=OFF", "-DENABLE_OPENJPEG=OFF")
    install("tesseract-ocr/tesseract", "5.5.6",
            "0344a7f4dee60cb59aa3898537db71e704657e7ed5d1ab3d4abf21f15c8a6cdd",
            "LICENSE", "-DBUILD_TRAINING_TOOLS=OFF", "-DGRAPHICS_DISABLED=ON",
            "-DENABLE_NATIVE=OFF", "-DDISABLE_ARCHIVE=ON", "-DDISABLE_CURL=ON",
            "-DDISABLE_TIFF=ON", "-DCMAKE_CXX_FLAGS=-DTESSERACT_DISABLE_DEBUG_FONTS")
    return prefix


if __name__ == "__main__":
    build()
