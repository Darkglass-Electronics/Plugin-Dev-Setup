#!/usr/bin/make -f
# Makefile for tinyhost #
# --------------------- #

CXX ?= g++

BUILD_CXX_FLAGS  = $(CPPFLAGS)
BUILD_CXX_FLAGS += $(CXXFLAGS)
BUILD_CXX_FLAGS += -Wall -Wextra -pipe -Wno-unused-parameter
BUILD_CXX_FLAGS += -fPIC -DPIC
BUILD_CXX_FLAGS += $(shell pkg-config --cflags lilv-0)
BUILD_CXX_FLAGS += -ffast-math -fno-finite-math-only
BUILD_CXX_FLAGS += -std=c++17

LINK_FLAGS  = $(LDFLAGS)
LINK_FLAGS += -Wl,--no-undefined
LINK_FLAGS += $(shell pkg-config --libs lilv-0)
LINK_FLAGS += -lm

ifeq ($(DEBUG),true)
BUILD_CXX_FLAGS += -DDEBUG -O0 -g
LINK_FLAGS +=
else
BUILD_CXX_FLAGS += -O3 -DNDEBUG $(BASE_OPTS) -fvisibility=hidden -fvisibility-inlines-hidden
LINK_FLAGS += -Wl,-O1,--as-needed,--strip-all
endif

ifneq (,$(findstring -D_DARKGLASS_DEVICE_PABLITO,$(CFLAGS)))
PABLITO = y
endif
ifeq ($(PABLITO),y)
LINK_FLAGS += -lfftw3
LINK_FLAGS += -lfftw3f
LINK_FLAGS += -lfftw3_threads
LINK_FLAGS += -lfftw3f_threads
# LINK_FLAGS += -lne10
endif

NAME = tiny-host

all: $(NAME)

$(NAME): $(NAME).cpp
	$(CXX) $^ $(BUILD_CXX_FLAGS) $(LINK_FLAGS) -o $@

clean:
	rm -f $(NAME)
