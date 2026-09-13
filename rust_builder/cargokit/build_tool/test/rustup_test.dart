import 'dart:io';

import 'package:build_tool/src/rustup.dart';
import 'package:build_tool/src/util.dart';
import 'package:test/test.dart';

void main() {
  tearDown(() {
    testRunCommandOverride = null;
  });

  test('skips custom rustup toolchains that rustup cannot query', () {
    testRunCommandOverride = (args) {
      if (args.executable == 'rustup' &&
          args.arguments.length == 2 &&
          args.arguments[0] == 'toolchain' &&
          args.arguments[1] == 'list') {
        return TestRunCommandResult(
          stdout: [
            'stable-aarch64-apple-darwin (active, default)',
            '1.89.0-sbpf-solana-v1.52',
            '1.89.0-aarch64-apple-darwin',
          ].join('\n'),
        );
      }
      if (args.executable == 'rustup' &&
          args.arguments.contains('--toolchain') &&
          args.arguments.contains('1.89.0-sbpf-solana-v1.52')) {
        throw CommandFailedException(
          executable: args.executable,
          arguments: args.arguments,
          result: ProcessResult(
            1,
            1,
            '',
            "error: invalid value '1.89.0-sbpf-solana-v1.52' for '--toolchain <TOOLCHAIN>'",
          ),
        );
      }
      if (args.executable == 'rustup' &&
          args.arguments.contains('target') &&
          args.arguments.contains('list')) {
        return TestRunCommandResult(stdout: 'aarch64-apple-darwin\n');
      }
      throw CommandFailedException(
        executable: args.executable,
        arguments: args.arguments,
        result: ProcessResult(1, 1, '', 'unexpected command'),
      );
    };

    final rustup = Rustup();
    expect(rustup.installedTargets('stable'), ['aarch64-apple-darwin']);
    expect(rustup.installedTargets('1.89.0'), ['aarch64-apple-darwin']);
    expect(rustup.installedTargets('1.89.0-sbpf-solana-v1.52'), isNull);
  });
}
