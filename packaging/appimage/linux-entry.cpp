#include <cstdio>

extern "C" int RunLuaFileAsWin(int argc, char **argv);

int main(int argc, char **argv)
{
	if (argc < 2)
	{
		std::fprintf(stderr, "Usage: pathofbuilding <Launch.lua> [arguments...]\n");
		return 2;
	}

	return RunLuaFileAsWin(argc - 1, argv + 1);
}
