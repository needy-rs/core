    private static native boolean movieFrame(int session, long pts,
        java.nio.ByteBuffer y, int ys, java.nio.ByteBuffer u, int us, int up,
        java.nio.ByteBuffer v, int vs, int vp);
    private static native void movieEnded(int session);

    public void startMovie(final int session) {
        new Thread(new Runnable() {
            public void run() {
                try {
                    decodeMovie(session);
                } catch (Exception error) {
                    Log.e("Needy", "MV playback failed", error);
                } finally {
                    movieEnded(session);
                }
            }
        }, "MV decoder").start();
    }

    private void decodeMovie(int session) throws java.io.IOException {
        android.media.MediaExtractor extractor = new android.media.MediaExtractor();
        android.media.MediaCodec codec = null;
        try {
            android.content.res.AssetFileDescriptor file = getAssets().openFd("assets/videos/INTERNETOVERDOSE.mp4");
            try {
                extractor.setDataSource(file.getFileDescriptor(), file.getStartOffset(), file.getLength());
            } finally {
                file.close();
            }
            extractor.selectTrack(0);
            android.media.MediaFormat format = extractor.getTrackFormat(0);
            format.setInteger(android.media.MediaFormat.KEY_COLOR_FORMAT,
                android.media.MediaCodecInfo.CodecCapabilities.COLOR_FormatYUV420Flexible);
            codec = android.media.MediaCodec.createDecoderByType("video/avc");
            codec.configure(format, null, null, 0);
            codec.start();
            Log.i("Needy", "MV decoder " + codec.getName());
            android.media.MediaCodec.BufferInfo info = new android.media.MediaCodec.BufferInfo();
            boolean eos = false;
            int idle = 0;
            while (idle < 500) {
                int input = eos ? -1 : codec.dequeueInputBuffer(0);
                if (input >= 0) {
                    java.nio.ByteBuffer data = codec.getInputBuffer(input);
                    int size = extractor.readSampleData(data, 0);
                    if (size < 0) {
                        codec.queueInputBuffer(input, 0, 0, 0, android.media.MediaCodec.BUFFER_FLAG_END_OF_STREAM);
                        eos = true;
                    } else {
                        codec.queueInputBuffer(input, 0, size, extractor.getSampleTime(), 0);
                        extractor.advance();
                    }
                }
                int output = codec.dequeueOutputBuffer(info, input >= 0 ? 0 : 10000);
                if (output < 0) {
                    if (input < 0) idle++;
                    continue;
                }
                idle = 0;
                try {
                    if (info.size > 0) {
                        android.media.Image image = codec.getOutputImage(output);
                        if (image == null) throw new java.io.IOException("No YUV image");
                        try {
                            android.media.Image.Plane[] p = image.getPlanes();
                            if (p.length != 3 || p[0].getPixelStride() != 1)
                                throw new java.io.IOException("Invalid YUV planes");
                            if (!movieFrame(session, info.presentationTimeUs,
                                p[0].getBuffer().slice(), p[0].getRowStride(),
                                p[1].getBuffer().slice(), p[1].getRowStride(), p[1].getPixelStride(),
                                p[2].getBuffer().slice(), p[2].getRowStride(), p[2].getPixelStride())) return;
                        } finally {
                            image.close();
                        }
                    }
                } finally {
                    codec.releaseOutputBuffer(output, false);
                }
                if ((info.flags & android.media.MediaCodec.BUFFER_FLAG_END_OF_STREAM) != 0) return;
            }
            throw new java.io.IOException("MV decoder stalled");
        } finally {
            extractor.release();
            if (codec != null) codec.release();
        }
    }
